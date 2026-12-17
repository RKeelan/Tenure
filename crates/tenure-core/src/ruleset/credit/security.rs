//! Security (M49): what stands behind an obligation, as rules that kinds of loan and farmers'
//! debts name. A rule lists the securities a debtor offers, in order, each with the most lent as
//! a share of its value.

use std::mem::discriminant;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::Sections;
use crate::document::Id;
use crate::ruleset::FieldError;
use crate::ruleset::calendar::check_unique;
use crate::ruleset::goods::{at_least_one, is_false};
use crate::ruleset::holdings::may_be_granted;
use crate::ruleset::mechanisms::Declared;
use crate::ruleset::number::Number;
use crate::ruleset::ordered::{check_uncovered, covers};
use crate::ruleset::society::{Entry, Power};
use crate::ruleset::switch::at_most;

/// A rule of security (M49): the securities a debtor offers for an obligation, in order.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Security {
    /// The rule's identifier.
    pub id: Id,
    /// The securities, at least one, in the order in which a debtor offers them, the first it
    /// has being taken.
    pub offers: Vec<Offer>,
}

impl Declared for Security {
    fn id(&self) -> &Id {
        &self.id
    }
}

/// A security a debtor offers.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Offer {
    /// The coming crop of a holding.
    Crop {
        /// The crop (M14).
        crop: Id,
        /// The most lent, in thousandths of the security's value, from 1 to 1000. Absent, its
        /// whole value.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        share: Option<Number<u32>>,
    },
    /// A holding charged with the debt but left with the debtor.
    Charge {
        /// The most lent, in thousandths of the holding's value, from 1 to 1000. Absent, its
        /// whole value.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        share: Option<Number<u32>>,
    },
    /// A holding handed to the creditor, who has its use and yield in place of the charge and
    /// bears its levies until it is redeemed for the same sum.
    Possession {
        /// Whether the debtor stays on and works it as the creditor's tenant; false if absent.
        #[serde(default, skip_serializing_if = "is_false")]
        tenant: bool,
        /// The years, at least 1, within which the debtor may redeem it. Absent, at any time.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        redeem: Option<Number<u32>>,
        /// The most lent, in thousandths of the holding's value, from 1 to 1000. Absent, its
        /// whole value.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        share: Option<Number<u32>>,
    },
    /// Goods placed in the lender's store for a term.
    Pawn {
        /// The goods pawned, each given once, none a flow good. Absent, any good that is not a
        /// flow good.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        goods: Vec<Id>,
        /// The days, at least 1, for which the goods stay in the store.
        days: Number<u32>,
        /// The most lent, in thousandths of the goods' value, from 1 to 1000. Absent, their
        /// whole value.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        share: Option<Number<u32>>,
    },
    /// The labour of a member of the debtor's household, or of the debtor, who enters a bond
    /// (M26) by pledge and serves the creditor in place of the charge.
    Labour {
        /// The bond, which is entered by pledge.
        bond: Id,
        /// The statuses (M25) whose holders may not be pledged, each given once. Absent, none.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        exempt: Vec<Id>,
        /// The most lent, in thousandths of the person's price under the bond, from 1 to 1000.
        /// Absent, the whole price.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        share: Option<Number<u32>>,
    },
    /// A person the debtor holds under a bond whose master may pledge them.
    Bonded {
        /// The bonds, at least one, each given once, each with the power to pledge.
        bonds: Vec<Id>,
        /// The most lent, in thousandths of the person's price under the bond, from 1 to 1000.
        /// Absent, the whole price.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        share: Option<Number<u32>>,
    },
    /// A claim the debtor holds on another (M7).
    Claim {
        /// The most lent, in thousandths of the claim's value, from 1 to 1000. Absent, its
        /// whole value.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        share: Option<Number<u32>>,
    },
    /// Stock the debtor owns in another's store (M20).
    Stored {
        /// The most lent, in thousandths of the stock's value, from 1 to 1000. Absent, its
        /// whole value.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        share: Option<Number<u32>>,
    },
    /// The receipts of a levy (M42) that the debtor receives, assigned to the creditor if the
    /// debtor defaults.
    Income {
        /// The levy.
        levy: Id,
    },
    /// The guarantee of the debtor's body (M35), or of the smaller group within it, whose
    /// members pay for the debtor by the body's key.
    Guarantee {
        /// The kind of actor of the body, which has a key.
        actor_kind: Id,
        /// Whether the debtor's smaller group within the body guarantees, rather than the whole
        /// body; false if absent.
        #[serde(default, skip_serializing_if = "is_false")]
        group: bool,
    },
    /// The guarantee of named households, the debtor's sureties.
    Sureties {
        /// The number of sureties, at least 1.
        count: Number<u32>,
    },
}

impl Offer {
    /// The offer's kind, as it is written.
    fn kind(&self) -> &'static str {
        match self {
            Self::Crop { .. } => "crop",
            Self::Charge { .. } => "charge",
            Self::Possession { .. } => "possession",
            Self::Pawn { .. } => "pawn",
            Self::Labour { .. } => "labour",
            Self::Bonded { .. } => "bonded",
            Self::Claim { .. } => "claim",
            Self::Stored { .. } => "stored",
            Self::Income { .. } => "income",
            Self::Guarantee { .. } => "guarantee",
            Self::Sureties { .. } => "sureties",
        }
    }

    /// The most lent, as a share of the security's value, for an offer that gives one.
    fn share(&self) -> Option<&Number<u32>> {
        match self {
            Self::Crop { share, .. }
            | Self::Charge { share }
            | Self::Possession { share, .. }
            | Self::Pawn { share, .. }
            | Self::Labour { share, .. }
            | Self::Bonded { share, .. }
            | Self::Claim { share }
            | Self::Stored { share } => share.as_ref(),
            Self::Income { .. } | Self::Guarantee { .. } | Self::Sureties { .. } => None,
        }
    }
}

/// Whether the offer `earlier` is taken wherever `later` would be: they are of one kind, and the
/// earlier is for the same crop, bond, levy or body, or for every good or bond the later is for,
/// and exempts no status that the later does not.
fn covers_offer(earlier: &Offer, later: &Offer) -> bool {
    if discriminant(earlier) != discriminant(later) {
        return false;
    }
    match (earlier, later) {
        (Offer::Crop { crop, .. }, Offer::Crop { crop: other, .. }) => crop == other,
        (Offer::Pawn { goods, .. }, Offer::Pawn { goods: other, .. }) => covers(goods, other),
        (
            Offer::Labour { bond, exempt, .. },
            Offer::Labour {
                bond: other,
                exempt: also,
                ..
            },
        ) => bond == other && exempt.iter().all(|status| also.contains(status)),
        (Offer::Bonded { bonds, .. }, Offer::Bonded { bonds: other, .. }) => covers(bonds, other),
        (Offer::Income { levy }, Offer::Income { levy: other }) => levy == other,
        (
            Offer::Guarantee { actor_kind, group },
            Offer::Guarantee {
                actor_kind: other,
                group: in_group,
            },
        ) => actor_kind == other && group == in_group,
        _ => true,
    }
}

impl Security {
    /// Whether the rule offers a holding, charged with the debt or handed to the creditor.
    #[must_use]
    pub fn offers_holding(&self) -> bool {
        self.offers
            .iter()
            .any(|offer| matches!(offer, Offer::Charge { .. } | Offer::Possession { .. }))
    }

    /// Whether the rule offers a holding handed to the creditor.
    #[must_use]
    pub fn hands_over_holdings(&self) -> bool {
        self.offers
            .iter()
            .any(|offer| matches!(offer, Offer::Possession { .. }))
    }

    /// Whether the rule offers a person who enters the bond `bond` by pledge.
    #[must_use]
    pub fn pledges_into(&self, bond: &Id) -> bool {
        self.offers
            .iter()
            .any(|offer| matches!(offer, Offer::Labour { bond: named, .. } if named == bond))
    }

    /// Whether the rule offers a person the debtor holds under the bond `bond`.
    #[must_use]
    pub fn pledges_under(&self, bond: &Id) -> bool {
        self.offers
            .iter()
            .any(|offer| matches!(offer, Offer::Bonded { bonds, .. } if bonds.contains(bond)))
    }

    /// The first offer, with its index, that is of one of the kinds `kinds`.
    pub(super) fn offer_of(&self, kinds: &[&str]) -> Option<(usize, &Offer)> {
        self.offers
            .iter()
            .enumerate()
            .find(|(_, offer)| kinds.contains(&offer.kind()))
    }

    /// Whether the rule offers a pledge, which the creditor holds and may keep, rather than only
    /// a guarantee or sureties.
    pub(super) fn offers_pledge(&self) -> bool {
        self.offer_of(&PLEDGES).is_some()
    }

    /// Whether the rule hands a holding over to the creditor to be redeemed within a term.
    pub(super) fn redeemable_within_term(&self) -> bool {
        self.offers.iter().any(|offer| {
            matches!(
                offer,
                Offer::Possession {
                    redeem: Some(_),
                    ..
                }
            )
        })
    }
}

/// The kinds of offer that a creditor holds and may keep, rather than a guarantee.
const PLEDGES: [&str; 9] = [
    "crop",
    "charge",
    "possession",
    "pawn",
    "labour",
    "bonded",
    "claim",
    "stored",
    "income",
];

/// Checks a rule of security against the sections before credit: at least one offer, none taken
/// wherever an earlier one is, each in the order of its fields.
pub(super) fn check_security(
    security: &Security,
    sections: &Sections<'_>,
) -> Result<(), FieldError> {
    if security.offers.is_empty() {
        return Err(FieldError::new("offers", "it offers no security"));
    }
    for (at, offer) in security.offers.iter().enumerate() {
        let within = |error: FieldError| error.within(&format!("offers[{at}]"));
        check_uncovered(&security.offers, at, "offers", "offer", covers_offer).map_err(within)?;
        check_offer(offer, sections).map_err(within)?;
    }
    Ok(())
}

/// Checks an offer: a declared crop; a holding only where some tenure's holdings may be pledged
/// under some value of its rights, and redeemed within at least a year; declared goods, given
/// once, none a flow good, pawned for at least a day; a declared bond entered by pledge, with a
/// price that values a person, and declared statuses given once; declared bonds, given
/// once, whose masters may pledge; a declared levy; a body with a key, and smaller groups where
/// a group guarantees; at least one surety; and a share from 1 to 1000.
fn check_offer(offer: &Offer, sections: &Sections<'_>) -> Result<(), FieldError> {
    match offer {
        Offer::Crop { crop, .. } => {
            sections.production.crop(crop, "crop")?;
        }
        Offer::Charge { .. } | Offer::Possession { .. } => {
            let pledged = sections.holdings.tenures.iter().any(|tenure| {
                may_be_granted(
                    tenure
                        .rights
                        .as_ref()
                        .and_then(|rights| rights.pledge.as_ref()),
                )
            });
            if !pledged {
                return Err(FieldError::new(
                    "kind",
                    "no tenure's holdings may be pledged, so no holding is offered",
                ));
            }
            if let Offer::Possession {
                redeem: Some(years),
                ..
            } = offer
            {
                at_least_one(years, "a number of years").map_err(|error| error.within("redeem"))?;
            }
        }
        Offer::Pawn { goods, days, .. } => {
            check_unique(goods, "goods")?;
            for (at, id) in goods.iter().enumerate() {
                let field = format!("goods[{at}]");
                if sections.terms.goods.good(id, &field)?.is_flow() {
                    return Err(FieldError::new(
                        field,
                        format!("`{id}` is a flow good, which is not kept in a store"),
                    ));
                }
            }
            at_least_one(days, "a number of days").map_err(|error| error.within("days"))?;
        }
        Offer::Labour { bond, exempt, .. } => {
            let found = sections.society.bond(bond, "bond")?;
            if !found
                .entry
                .iter()
                .any(|entry| matches!(entry, Entry::Pledge { .. }))
            {
                return Err(FieldError::new(
                    "bond",
                    format!("no one enters `{bond}` by pledge"),
                ));
            }
            if found.price.is_none() {
                return Err(FieldError::new(
                    "bond",
                    format!("`{bond}` has no price, so a person under it has no value to lend on"),
                ));
            }
            check_unique(exempt, "exempt")?;
            for (at, id) in exempt.iter().enumerate() {
                sections.society.status(id, &format!("exempt[{at}]"))?;
            }
        }
        Offer::Bonded { bonds, .. } => {
            if bonds.is_empty() {
                return Err(FieldError::new("bonds", "it names no bond"));
            }
            check_unique(bonds, "bonds")?;
            for (at, id) in bonds.iter().enumerate() {
                let field = format!("bonds[{at}]");
                let found = sections.society.bond(id, &field)?;
                if !found.powers.contains(&Power::Pledge) {
                    return Err(FieldError::new(
                        field,
                        format!("the master may not pledge a person under `{id}`"),
                    ));
                }
            }
        }
        Offer::Claim { .. } | Offer::Stored { .. } => {}
        Offer::Income { levy } => {
            sections.levies.levy(levy, "levy")?;
        }
        Offer::Guarantee { actor_kind, group } => {
            let body = sections.actors.body(actor_kind, "actor_kind")?;
            let rules = body.rules.as_ref();
            if rules.and_then(|rules| rules.key).is_none() {
                return Err(FieldError::new(
                    "actor_kind",
                    format!(
                        "`{actor_kind}` has no key, by which its members would pay for the debtor"
                    ),
                ));
            }
            if *group && rules.and_then(|rules| rules.groups.as_ref()).is_none() {
                return Err(FieldError::new(
                    "group",
                    format!("`{actor_kind}` has no smaller groups to guarantee its members"),
                ));
            }
        }
        Offer::Sureties { count } => {
            at_least_one(count, "a number of sureties").map_err(|error| error.within("count"))?;
        }
    }
    if let Some(share) = offer.share() {
        at_least_one(share, "a share").map_err(|error| error.within("share"))?;
        at_most(share, 1000, "a share").map_err(|error| error.within("share"))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
