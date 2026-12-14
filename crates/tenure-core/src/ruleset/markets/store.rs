//! Kinds of store (mechanism M20): where a store of each kind lies, the rate at which it loses
//! each group of goods, its capacity, whether it holds goods that belong to others and on what
//! terms, and whether it is fireproof.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::MarketsSection;
use crate::document::Id;
use crate::fixed::Money;
use crate::ruleset::FieldError;
use crate::ruleset::calendar::check_unique;
use crate::ruleset::goods::{at_least_one, is_false};
use crate::ruleset::mechanisms::Declared;
use crate::ruleset::number::Number;
use crate::ruleset::switch::at_most;

/// A kind of store (M20).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct StoreKind {
    /// The kind's identifier.
    pub id: Id,
    /// Where stores of the kind lie, at least one, each kind of place given once.
    pub attached: Vec<Attachment>,
    /// The rate at which the kind loses some groups of goods, each group given once. A good of a
    /// group not given is lost at its own keeping rate, as in a household's store.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub losses: Vec<StoreLoss>,
    /// The goods one store of the kind holds, in kilograms of chargeable mass, at least 1.
    pub capacity: Number<u32>,
    /// Whether the kind holds goods that belong to someone other than its keeper, and on what
    /// terms. Absent, it holds only its keeper's goods.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custody: Option<Custody>,
    /// Whether goods in it survive a fire (M58); false if absent.
    #[serde(default, skip_serializing_if = "is_false")]
    pub fireproof: bool,
}

impl Declared for StoreKind {
    fn id(&self) -> &Id {
        &self.id
    }
}

/// A kind of place where stores of a kind lie.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Attachment {
    /// In buildings of the types (M55) that list the kind among their stores.
    Building {},
    /// In the dwellings of households of some classes (M27), one store to a household.
    Dwelling {
        /// The classes, each given once. Absent, every class.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        classes: Vec<Id>,
    },
    /// In rural units, one store to each of a unit's households.
    RuralUnit {},
    /// At depots on routes (M22, M24).
    Depot {},
}

impl Attachment {
    /// The kind of place, as JSON names it.
    fn name(&self) -> &'static str {
        match self {
            Self::Building {} => "building",
            Self::Dwelling { .. } => "dwelling",
            Self::RuralUnit {} => "rural-unit",
            Self::Depot {} => "depot",
        }
    }
}

/// The rate at which a kind of store loses the goods of a group.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct StoreLoss {
    /// The group of goods.
    pub group: Id,
    /// The share lost, in thousandths, at most 1000. A share of 0 is a store that loses none of
    /// the group.
    pub share: Number<u32>,
    /// The days over which it is lost, at least 1.
    pub days: Number<u32>,
}

/// The terms on which a kind of store holds goods that belong to others. The goods stay their
/// owner's, and can change owner where they lie.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Custody {
    /// What the owner pays the keeper. Absent, nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rent: Option<Rent>,
    /// Whether the keeper pays the owner the value of what is lost in store; false if absent.
    #[serde(default, skip_serializing_if = "is_false")]
    pub liable: bool,
}

/// The rent an owner pays the keeper of a store for goods held there.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Rent {
    /// Money for each `per` kilograms of chargeable mass held for each `days` days.
    Money {
        /// The money, at least 1 base unit.
        money: Number<Money>,
        /// The kilograms of chargeable mass it is paid for, at least 1.
        per: Number<u32>,
        /// The days it is paid for, at least 1.
        days: Number<u32>,
    },
    /// A share of the goods held, taken over each `days` days.
    Share {
        /// The share, in thousandths, from 1 to 1000.
        share: Number<u32>,
        /// The days over which it is taken, at least 1.
        days: Number<u32>,
    },
}

impl MarketsSection {
    /// The declared kind of store `id`, or an error in the field `field` if there is none.
    ///
    /// # Errors
    ///
    /// No kind of store is declared with the identifier `id`.
    pub fn store_kind(&self, id: &Id, field: &str) -> Result<&StoreKind, FieldError> {
        self.stores
            .get(id.as_str())
            .ok_or_else(|| FieldError::new(field, format!("there is no kind of store `{id}`")))
    }

    /// Checks the kinds of store, each against the section's groups of goods, and then that no
    /// two kinds are the store of one class's dwellings.
    ///
    /// # Errors
    ///
    /// The first field found that breaks a rule, with its path from the top of the file.
    pub(super) fn check_stores(&self) -> Result<(), FieldError> {
        for store in &self.stores {
            self.check_store(store)
                .map_err(|error| error.within(&format!("stores[{}]", store.id)))?;
        }
        let dwellings: Vec<(&Id, &[Id])> = self
            .stores
            .iter()
            .filter_map(|store| {
                store
                    .attached
                    .iter()
                    .find_map(|attachment| match attachment {
                        Attachment::Dwelling { classes } => Some((&store.id, classes.as_slice())),
                        _ => None,
                    })
            })
            .collect();
        for (at, (store, classes)) in dwellings.iter().enumerate() {
            for (earlier, earlier_classes) in &dwellings[..at] {
                let shared = match (classes.is_empty(), earlier_classes.is_empty()) {
                    (true, true) => Some("every class".to_owned()),
                    (true, false) => Some(format!("the class `{}`", earlier_classes[0])),
                    (false, true) => Some(format!("the class `{}`", classes[0])),
                    (false, false) => classes
                        .iter()
                        .find(|class| earlier_classes.contains(class))
                        .map(|class| format!("the class `{class}`")),
                };
                if let Some(whose) = shared {
                    return Err(FieldError::new(
                        format!("stores[{store}].attached"),
                        format!(
                            "the dwellings of {whose} already have the kind of store \
                             `{earlier}`, and a household has one store in its dwelling"
                        ),
                    ));
                }
            }
        }
        Ok(())
    }

    fn check_store(&self, store: &StoreKind) -> Result<(), FieldError> {
        if store.attached.is_empty() {
            return Err(FieldError::new(
                "attached",
                "the kind lies nowhere: it is attached to no kind of place",
            ));
        }
        for (at, attachment) in store.attached.iter().enumerate() {
            if store.attached[..at]
                .iter()
                .any(|earlier| earlier.name() == attachment.name())
            {
                return Err(FieldError::new(
                    format!("attached[{at}]"),
                    format!("`{}` is given twice", attachment.name()),
                ));
            }
            if let Attachment::Dwelling { classes } = attachment {
                check_unique(classes, "classes")
                    .map_err(|error| error.within(&format!("attached[{at}]")))?;
            }
        }
        for (at, loss) in store.losses.iter().enumerate() {
            let within = |error: FieldError| error.within(&format!("losses[{at}]"));
            if self.groups.get(loss.group.as_str()).is_none() {
                return Err(within(FieldError::new(
                    "group",
                    format!("there is no group of goods `{}`", loss.group),
                )));
            }
            if store.losses[..at]
                .iter()
                .any(|earlier| earlier.group == loss.group)
            {
                return Err(within(FieldError::new(
                    "group",
                    format!("`{}` has an earlier loss", loss.group),
                )));
            }
            at_most(&loss.share, 1000, "a share in thousandths")
                .map_err(|error| within(error.within("share")))?;
            at_least_one(&loss.days, "a number of days")
                .map_err(|error| within(error.within("days")))?;
        }
        at_least_one(&store.capacity, "a capacity in kilograms")
            .map_err(|error| error.within("capacity"))?;
        if let Some(rent) = store
            .custody
            .as_ref()
            .and_then(|custody| custody.rent.as_ref())
        {
            check_rent(rent).map_err(|error| error.within("custody.rent"))?;
        }
        Ok(())
    }
}

fn check_rent(rent: &Rent) -> Result<(), FieldError> {
    match rent {
        Rent::Money { money, per, days } => {
            if money.get().0 < 1 {
                return Err(FieldError::new(
                    "money",
                    "a rent in money is at least 1 base unit",
                ));
            }
            at_least_one(per, "a number of kilograms").map_err(|error| error.within("per"))?;
            at_least_one(days, "a number of days").map_err(|error| error.within("days"))
        }
        Rent::Share { share, days } => {
            at_least_one(share, "a share of the goods").map_err(|error| error.within("share"))?;
            at_most(share, 1000, "a share in thousandths")
                .map_err(|error| error.within("share"))?;
            at_least_one(days, "a number of days").map_err(|error| error.within("days"))
        }
    }
}

#[cfg(test)]
mod tests;
