//! The rules of a body (mechanism M35): its places, entry, ranks and officers, rules of work, the
//! status its membership confers, the key and joint liability by which its members share what it
//! owes, and what it does with land. Each rule fits the members of some bodies only: a craft's
//! places, apprentices and rules of work are for a body of the practitioners of occupations, and
//! the consent to a transfer of a holding, the forfeit of one and a reallotment for a body of
//! holders.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{ActorKind, Context, Members, Revenue};
use crate::document::Id;
use crate::fixed::Quantity;
use crate::ruleset::FieldError;
use crate::ruleset::calendar::check_unique;
use crate::ruleset::goods::{at_least_one, is_false, positive_quantity};
use crate::ruleset::number::Number;
use crate::ruleset::switch::{Switched, at_most};
use crate::ruleset::work::Period;

/// The rules of a body: how many members it has, how they enter, its ranks and officers, the
/// rules of work it sets and the status its membership confers. Its levies, such as an entry
/// fee, dues and fines, are levies (M42), not rules of the body. The years of an apprenticeship
/// and the fees and vacancies of rising in a craft are the grades of its occupations (M30).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct BodyRules {
    /// For a body of the practitioners of occupations, a fixed number of places in each body.
    /// Absent, it is open.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub places: Option<Places>,
    /// Whether its members' tenants are shut out of it; false if absent.
    #[serde(default, skip_serializing_if = "is_false")]
    pub tenants_excluded: bool,
    /// The size of the smaller groups within it, such as fives or tens, that guarantee their
    /// members, at least 2. Absent, it has none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub groups: Option<Number<u32>>,
    /// How a household enters it, beyond the rule of its members. Absent, by that rule alone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entry: Option<Entry>,
    /// Its ranks, lowest first, each given once. Absent, it has none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ranks: Vec<Id>,
    /// The office (M36) of the kind that heads it. Absent, it has no head.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub head: Option<Id>,
    /// The offices of the kind of its wardens, each given once. Absent, it has none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub wardens: Vec<Id>,
    /// The office of the kind that keeps its register. Absent, it keeps none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub register: Option<Id>,
    /// For a body of the practitioners of occupations, the rules of work it sets its members
    /// (M2). Absent, none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub work: Option<WorkRules>,
    /// The status (M25) that membership confers, for a body whose members are not the holders
    /// of a status. Absent, none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<Id>,
    /// The key by which it shares among its members what it owes as a whole and its own
    /// expenses (M42). Absent, it shares nothing among them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<Key>,
    /// For a body with a key, its joint liability, by which the other members make good a
    /// member's failure to pay their share. Absent, a member's failure leaves the body in arrears
    /// to its creditor.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub joint: Option<Joint>,
    /// What it does with land. Absent, nothing beyond what its members' tenure and common rights
    /// say.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub land: Option<LandRules>,
}

/// The key by which a body shares among its members what it owes as a whole and its expenses.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Key {
    /// By the persons of each member's household.
    Heads,
    /// Equally among its member households.
    Households,
    /// By each member's assessment (M39).
    Assessment,
    /// By the frontage of each member's holdings.
    Frontage,
    /// By each member's band of assessment (M39).
    Band,
    /// By each member's wealth as the body judges it.
    Wealth,
}

/// The joint liability of a body's members for what it owes as a whole.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Joint {
    /// What a member who fails to pay their share then owes.
    #[serde(rename = "default")]
    pub on_default: Defaulted,
}

/// What a member who fails to pay their share of what a body owes then owes the body.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Defaulted {
    /// The same amount, carried as arrears to the body.
    Arrears,
    /// For a body of holders, the holding, which falls in hand to the body and which its head
    /// regrants by the regrant rule of the holding's tenure (M38).
    Forfeit,
}

/// What a body does with land.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct LandRules {
    /// For a body of holders, a general reallotment of its members' holdings by lot. Absent,
    /// none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reallotment: Option<Reallotment>,
    /// The land it holds and does not need, which it lets. Absent, it lets none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lets: Option<Letting>,
}

/// A general reallotment by lot of a body's members' holdings, which moves holdings and nothing
/// else.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Reallotment {
    /// The years between reallotments, at least 1.
    pub years: Number<u32>,
    /// The kinds of land (M14) it reallots, at least one, each given once, none closed to all
    /// use.
    pub land_kinds: Vec<Id>,
}

/// The tenure on which a body lets the land it holds and does not need.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Letting {
    /// The tenure (M38), the dues and rents of whose holdings a fund of the kind receives.
    pub tenure: Id,
}

/// The fixed places of a body of the practitioners of occupations, each a share that passes with
/// its holder's establishment by sale or inheritance. A grade of an occupation whose rise needs a
/// vacancy waits for a vacant place.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Places {
    /// The places in each body, at least 1. A switch that an actor sets scales them.
    pub count: Switched<Number<u32>>,
    /// The quantity of an input that each place gives its holder. Absent, none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input: Option<PlaceInput>,
}

/// The quantity of an input that a place gives its holder, such as a quota of grain to grind.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PlaceInput {
    /// The good (M9), which is not a flow good.
    pub good: Id,
    /// The quantity a year, at least 1, in thousandths of the good's unit or in items. A switch
    /// that an actor sets scales it.
    pub quantity: Switched<Number<Quantity>>,
}

/// How a household enters a body, beyond the rule of its members.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    /// For a body of the practitioners of occupations, the apprentices a member may take.
    /// Absent, any number on any term.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub apprentices: Option<Apprentices>,
    /// For a body of the practitioners of occupations, whether a member's child enters by
    /// descent; false if absent.
    #[serde(default, skip_serializing_if = "is_false")]
    pub descent: bool,
    /// For a body of the practitioners of occupations, whether a household may enter by
    /// purchase; false if absent.
    #[serde(default, skip_serializing_if = "is_false")]
    pub purchase: bool,
    /// For a body of holders, the consent it gives to the transfer of a holding to a newcomer.
    /// Absent, a transfer needs none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub consent: Option<Consent>,
}

/// The apprentices that a member of a body may take.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Apprentices {
    /// The term of hire (M31) on which they are bound, for a term worked, of an occupation whose
    /// practitioners are the members.
    pub hire: Id,
    /// The most a member may have at once, at least 1. Absent, any number.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub most: Option<Number<u32>>,
}

/// The consent a body gives to the transfer of a holding to a newcomer.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Consent {
    /// The share of transfers it refuses, in thousandths, from 1 to 1000.
    pub refused: Number<u32>,
}

/// The rules of work a body sets its members.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WorkRules {
    /// Whether night work is forbidden; false if absent.
    #[serde(default, skip_serializing_if = "is_false")]
    pub no_night_work: bool,
    /// The marks (M1) of the days on which members' establishments are closed, each given once.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub closed: Vec<Id>,
    /// Whether its search for faults of work reaches non-members; false if absent.
    #[serde(default, skip_serializing_if = "is_false")]
    pub search_reaches_others: bool,
}

/// The error for a rule in the field `field` that fits only a body of the practitioners of
/// occupations.
fn not_a_craft(field: &str, what: &str) -> FieldError {
    FieldError::new(
        field,
        format!("its members are not the practitioners of occupations, so it has no {what}"),
    )
}

/// The error for a rule in the field `field` that fits only a body of holders.
fn not_holders(field: &str, what: &str) -> FieldError {
    FieldError::new(
        field,
        format!("its members do not hold under a tenure, so it has no {what}"),
    )
}

/// Checks the rules of the body `kind`.
pub(super) fn check_rules(
    kind: &ActorKind,
    rules: &BodyRules,
    context: &Context<'_>,
) -> Result<(), FieldError> {
    let Some(members) = &kind.members else {
        return Err(FieldError::new(
            "",
            "the kind has no members, so it is not a body and has no rules of one",
        ));
    };
    let craft = match members {
        Members::Occupations { occupations } => Some(occupations),
        _ => None,
    };
    let holders = matches!(members, Members::Holders { .. });
    if let Some(places) = &rules.places {
        if craft.is_none() {
            return Err(not_a_craft("places", "fixed places"));
        }
        check_places(places, context).map_err(|error| error.within("places"))?;
    }
    if let Some(groups) = &rules.groups
        && groups.get() < 2
    {
        return Err(FieldError::new(
            "groups",
            format!(
                "a group of {} does not guarantee another member",
                groups.get()
            ),
        ));
    }
    if let Some(entry) = &rules.entry {
        check_entry(entry, craft, holders, context).map_err(|error| error.within("entry"))?;
    }
    check_unique(&rules.ranks, "ranks")?;
    let offices = rules
        .head
        .iter()
        .map(|office| (office, "head".to_owned()))
        .chain(
            rules
                .wardens
                .iter()
                .enumerate()
                .map(|(at, office)| (office, format!("wardens[{at}]"))),
        )
        .chain(
            rules
                .register
                .iter()
                .map(|office| (office, "register".to_owned())),
        );
    let mut seen: Vec<&Id> = Vec::new();
    for (office, field) in offices {
        if kind.offices.get(office.as_str()).is_none() {
            return Err(FieldError::new(
                field,
                format!("`{}` has no office `{office}`", kind.id),
            ));
        }
        if seen.contains(&office) {
            return Err(FieldError::new(
                field,
                format!("`{office}` is already one of the body's officers"),
            ));
        }
        seen.push(office);
    }
    if let Some(work) = &rules.work {
        if craft.is_none() {
            return Err(not_a_craft("work", "rules of work"));
        }
        if *work == WorkRules::default() {
            return Err(FieldError::new("work", "it sets no rule"));
        }
        check_unique(&work.closed, "work.closed")?;
        for (at, mark) in work.closed.iter().enumerate() {
            if context.calendar.marks.get(mark.as_str()).is_none() {
                return Err(FieldError::new(
                    format!("work.closed[{at}]"),
                    format!("there is no mark `{mark}`"),
                ));
            }
        }
    }
    if let Some(status) = &rules.status {
        if let Members::Status { status: held } = members {
            return Err(FieldError::new(
                "status",
                format!("its members hold `{held}` already, so membership confers no status"),
            ));
        }
        let declared = context.society.status(status, "status")?;
        if declared.bondable {
            return Err(FieldError::new(
                "status",
                format!("`{status}` is bondable, and membership confers no bond"),
            ));
        }
    }
    if let Some(joint) = &rules.joint {
        if rules.key.is_none() {
            return Err(FieldError::new(
                "joint",
                "it has no key by which the other members make good a member's failure",
            ));
        }
        if joint.on_default == Defaulted::Forfeit {
            if !holders {
                return Err(not_holders("joint.default", "holding to forfeit"));
            }
            if rules.head.is_none() {
                return Err(FieldError::new(
                    "joint.default",
                    "it has no head to regrant a forfeited holding",
                ));
            }
        }
    }
    if let Some(land) = &rules.land {
        check_land(kind, land, holders, context).map_err(|error| error.within("land"))?;
    }
    Ok(())
}

fn check_land(
    kind: &ActorKind,
    land: &LandRules,
    holders: bool,
    context: &Context<'_>,
) -> Result<(), FieldError> {
    if *land == LandRules::default() {
        return Err(FieldError::new("", "it gives no rule of land"));
    }
    if let Some(reallotment) = &land.reallotment {
        if !holders {
            return Err(not_holders("reallotment", "holdings to reallot"));
        }
        at_least_one(&reallotment.years, "a number of years")
            .map_err(|error| error.within("reallotment.years"))?;
        if reallotment.land_kinds.is_empty() {
            return Err(FieldError::new(
                "reallotment.land_kinds",
                "it reallots no kind of land",
            ));
        }
        check_unique(&reallotment.land_kinds, "reallotment.land_kinds")?;
        for (at, id) in reallotment.land_kinds.iter().enumerate() {
            let field = format!("reallotment.land_kinds[{at}]");
            if context.production.land_kind(id, &field)?.is_closed() {
                return Err(FieldError::new(
                    field,
                    format!("`{id}` is closed to all use, so no one holds it to reallot"),
                ));
            }
        }
    }
    if let Some(lets) = &land.lets {
        let received = kind.funds.iter().any(|fund| {
            fund.revenues.iter().any(
                |revenue| matches!(revenue, Revenue::Holdings { tenure } if *tenure == lets.tenure),
            )
        });
        if !received {
            return Err(FieldError::new(
                "lets.tenure",
                format!(
                    "no fund of `{}` receives the dues and rents of its holdings under `{}`, so \
                     the rent has nowhere to go",
                    kind.id, lets.tenure
                ),
            ));
        }
    }
    Ok(())
}

fn check_places(places: &Places, context: &Context<'_>) -> Result<(), FieldError> {
    places
        .count
        .check(context.switches, |count| {
            at_least_one(count, "a number of places")
        })
        .map_err(|error| error.within("count"))?;
    if let Some(input) = &places.input {
        if context.goods.good(&input.good, "input.good")?.is_flow() {
            return Err(FieldError::new(
                "input.good",
                format!(
                    "`{}` is a flow good, which a place cannot give in a quantity",
                    input.good
                ),
            ));
        }
        input
            .quantity
            .check(context.switches, |quantity| {
                positive_quantity(quantity, "a quantity")
            })
            .map_err(|error| error.within("input.quantity"))?;
    }
    Ok(())
}

fn check_entry(
    entry: &Entry,
    craft: Option<&Vec<Id>>,
    holders: bool,
    context: &Context<'_>,
) -> Result<(), FieldError> {
    if *entry == Entry::default() {
        return Err(FieldError::new("", "it gives no rule of entry"));
    }
    if let Some(apprentices) = &entry.apprentices {
        let Some(occupations) = craft else {
            return Err(not_a_craft("apprentices", "apprentices"));
        };
        let term = context
            .work
            .term_of_hire(&apprentices.hire, "apprentices.hire")?;
        if !occupations.contains(&term.occupation) {
            return Err(FieldError::new(
                "apprentices.hire",
                format!(
                    "`{}` is a term of `{}`, which the members do not practise",
                    apprentices.hire, term.occupation
                ),
            ));
        }
        if !matches!(term.period, Period::Term { .. }) {
            return Err(FieldError::new(
                "apprentices.hire",
                format!(
                    "`{}` is not for a term worked, so no apprentice is bound on it",
                    apprentices.hire
                ),
            ));
        }
        if let Some(most) = &apprentices.most {
            at_least_one(most, "a number of apprentices")
                .map_err(|error| error.within("apprentices.most"))?;
        }
    }
    if craft.is_none() {
        if entry.descent {
            return Err(not_a_craft("descent", "entry by descent"));
        }
        if entry.purchase {
            return Err(not_a_craft("purchase", "entry by purchase"));
        }
    }
    if let Some(consent) = &entry.consent {
        if !holders {
            return Err(not_holders(
                "consent",
                "transfer of a holding to consent to",
            ));
        }
        at_least_one(&consent.refused, "a share")
            .map_err(|error| error.within("consent.refused"))?;
        at_most(&consent.refused, 1000, "a share in thousandths")
            .map_err(|error| error.within("consent.refused"))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
