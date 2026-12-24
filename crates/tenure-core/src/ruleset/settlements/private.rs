//! The private building rule (M65): how holders build, divide, join and let decay ordinary
//! buildings without commands, by the shortage or surplus of each kind of dwelling in a
//! district, how households build homes to live in, and how they open establishments where a
//! district is poorly served.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{Sections, SettlementsSection, Starter, WorkKind};
use crate::document::Id;
use crate::ruleset::FieldError;
use crate::ruleset::actors::SurplusStep;
use crate::ruleset::calendar::check_unique;
use crate::ruleset::goods::{at_least_one, is_false};
use crate::ruleset::levies::{DueAmount, LevyBase};
use crate::ruleset::number::Number;
use crate::ruleset::society::{Asset, Class, Ladder, Want};
use crate::ruleset::switch::at_most;

/// The private building rule (M65), applied at each monthly pass to each district.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PrivateBuilding {
    /// The months over which a district's shortage of each kind of dwelling is averaged, at
    /// least 1.
    pub months: Number<u32>,
    /// The years within which a dwelling's rent, at the occupancy the shortage leads a holder to
    /// expect, must repay its build cost (M55), at least 1.
    pub payback: Number<u32>,
    /// The classes (M27) of the households that build, each given once, whose ladder of wants
    /// puts money toward a new building.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub households: Vec<Id>,
    /// The kinds of actor (M35) that build, each given once, paying from a fund's building step.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub actors: Vec<Id>,
    /// The kinds of loan (M48) a builder may borrow on, each given once. Absent, none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub loans: Vec<Id>,
    /// Whether a tenant may build on a rented plot; false if absent.
    #[serde(default, skip_serializing_if = "is_false")]
    pub tenants: bool,
    /// Where holders build, in order of preference, at least one, each given once.
    pub sites: Vec<Site>,
    /// The households that build a home to live in. Absent, none do, and every building is built
    /// to let.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub own_homes: Option<OwnHomes>,
    /// What holders do with dwellings in surplus. Absent, nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub surplus: Option<Surplus>,
    /// When households open new establishments. Absent, they open none of themselves.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub establishments: Option<NewEstablishments>,
}

/// Where a holder builds, each only where the building rule allows it (M54).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Site {
    /// Dividing an existing building into more dwellings.
    DivideBuilding,
    /// A vacant lot.
    Vacant,
    /// The back of a plot.
    Back,
    /// An added storey.
    Storey,
    /// Dividing a plot.
    DividePlot,
    /// Over the street.
    OverStreet,
    /// On public ground.
    PublicGround,
    /// Lots along the roads outside the gates.
    Outside,
}

impl Site {
    /// The site's name, as the ruleset writes it.
    fn name(self) -> &'static str {
        match self {
            Self::DivideBuilding => "divide-building",
            Self::Vacant => "vacant",
            Self::Back => "back",
            Self::Storey => "storey",
            Self::DividePlot => "divide-plot",
            Self::OverStreet => "over-street",
            Self::PublicGround => "public-ground",
            Self::Outside => "outside",
        }
    }
}

/// The households that build a home to live in, when and where.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct OwnHomes {
    /// The classes (M27) of the households that build, at least one, each given once, whose
    /// ladder of wants puts money toward a house or a new building and has a step of dwelling
    /// that is the whole of a building type started as an own home.
    pub classes: Vec<Id>,
    /// The months for which a household has looked for a home (M62) before it builds, at least 1.
    /// It builds the dearest step of dwelling its money reaches that is the whole of such a type.
    pub months: Number<u32>,
    /// The ways a household may build, in order of preference, at least one, each given once.
    pub sites: Vec<HomeSite>,
    /// Whether a building with sitting tenants may be bought and cleared; false if absent.
    #[serde(default, skip_serializing_if = "is_false")]
    pub sitting_tenants: bool,
}

/// Where a household builds a home to live in, each only where the building rule allows it (M54).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum HomeSite {
    /// A vacant lot that it holds or buys.
    Vacant,
    /// The plot of a ruin or a poorer building that it buys and clears.
    Replace,
}

impl HomeSite {
    /// The site's name, as the ruleset writes it.
    fn name(self) -> &'static str {
        match self {
            Self::Vacant => "vacant",
            Self::Replace => "replace",
        }
    }
}

/// What holders do when dwellings of a kind stand empty in a district.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Surplus {
    /// The share of the dwellings of a kind standing empty beyond which they are in surplus, in
    /// thousandths from 1 to 1000.
    pub share: Number<u32>,
    /// The months for which they stand empty beyond it, at least 1.
    pub months: Number<u32>,
    /// What holders do, each response given once, the shares coming to at most 1000. The rest
    /// do nothing.
    pub responses: Vec<SurplusResponse>,
}

/// A response of holders to a surplus, with the share of them that make it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SurplusResponse {
    /// The response.
    pub response: Response,
    /// The share of holders that make it, in thousandths, at least 1.
    pub share: Number<u32>,
}

/// What a holder does with a building in surplus.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Response {
    /// Stop paying upkeep and let it decay (M55).
    Decay,
    /// Join it to a neighbour.
    Join,
    /// Rebuild it as a kind that is short.
    Rebuild,
    /// Clear the plot to garden or yard.
    Clear,
}

impl Response {
    /// The response's name, as the ruleset writes it.
    fn name(self) -> &'static str {
        match self {
            Self::Decay => "decay",
            Self::Join => "join",
            Self::Rebuild => "rebuild",
            Self::Clear => "clear",
        }
    }
}

/// When households open new establishments.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct NewEstablishments {
    /// The distance, in metres, at least 1, beyond which the households of a district going to
    /// a kind of establishment lead one of the kind to open.
    pub distance: Number<u32>,
    /// Whether a market short of its goods leads one to open; false if absent.
    #[serde(default, skip_serializing_if = "is_false")]
    pub markets: bool,
}

/// Checks the private building rule against the section's kinds of work and the classes, kinds
/// of actor, funds, kinds of loan and dues of earlier sections.
pub(super) fn check_private(
    rule: &PrivateBuilding,
    section: &SettlementsSection,
    sections: &Sections<'_>,
) -> Result<(), FieldError> {
    at_least_one(&rule.months, "a number of months").map_err(|error| error.within("months"))?;
    at_least_one(&rule.payback, "a number of years").map_err(|error| error.within("payback"))?;
    if rule.households.is_empty() && rule.actors.is_empty() {
        return Err(FieldError::new("", "neither households nor actors build"));
    }
    check_unique(&rule.households, "households")?;
    for (at, id) in rule.households.iter().enumerate() {
        let field = format!("households[{at}]");
        let class = sections.society.class(id, &field)?;
        if !ladders(class).any(|ladder| saves_for(ladder, &[Asset::Building])) {
            return Err(FieldError::new(
                field,
                format!("no ladder of wants of `{id}` puts money toward a new building"),
            ));
        }
    }
    check_unique(&rule.actors, "actors")?;
    for (at, id) in rule.actors.iter().enumerate() {
        let field = format!("actors[{at}]");
        let kind = sections.actors.actor_kind(id, &field)?;
        let builds = kind.funds.iter().any(|fund| {
            fund.surplus.iter().any(|step| match step {
                SurplusStep::Build { work } => section
                    .works
                    .get(work.as_str())
                    .is_some_and(|work| work.started_by.contains(&Starter::Private)),
                _ => false,
            })
        });
        if !builds {
            return Err(FieldError::new(
                field,
                format!("no fund of `{id}` has a building step for a kind of work the rule starts"),
            ));
        }
    }
    check_unique(&rule.loans, "loans")?;
    for (at, id) in rule.loans.iter().enumerate() {
        sections.credit.loan(id, &format!("loans[{at}]"))?;
    }
    if rule.sites.is_empty() {
        return Err(FieldError::new("sites", "it names no site"));
    }
    for (at, site) in rule.sites.iter().enumerate() {
        if rule.sites[..at].contains(site) {
            return Err(FieldError::new(
                format!("sites[{at}]"),
                format!("`{}` is given twice", site.name()),
            ));
        }
    }
    if let Some(homes) = &rule.own_homes {
        check_own_homes(homes, section, sections).map_err(|error| error.within("own_homes"))?;
    }
    if let Some(surplus) = &rule.surplus {
        check_surplus(surplus, section).map_err(|error| error.within("surplus"))?;
    }
    if let Some(establishments) = &rule.establishments {
        at_least_one(&establishments.distance, "a distance")
            .map_err(|error| error.within("establishments.distance"))?;
    }
    Ok(())
}

/// The ladders of wants of a class and of its grades.
fn ladders(class: &Class) -> impl Iterator<Item = &Ladder> {
    let grades = class.grades.iter();
    class
        .ladder
        .iter()
        .chain(grades.filter_map(|grade| grade.ladder.as_ref()))
}

/// Whether a ladder of wants has a rung that puts money toward one of the kinds of asset
/// `assets`.
fn saves_for(ladder: &Ladder, assets: &[Asset]) -> bool {
    ladder
        .rungs
        .iter()
        .any(|rung| matches!(&rung.want, Want::Asset { asset, .. } if assets.contains(asset)))
}

/// Whether a ladder of wants puts money toward a home, by a rung for a house or a new building.
fn saves_for_home(ladder: &Ladder) -> bool {
    saves_for(ladder, &[Asset::House, Asset::Building])
}

/// Whether a ladder of wants has a step of dwelling that is the whole of a building of the kind
/// `work`, which is started as an own home. The share declared first is the whole of a building.
fn seeks_own_home(ladder: &Ladder, work: &WorkKind, sections: &Sections<'_>) -> bool {
    let whole = sections.society.dwelling_shares.iter().next();
    work.started_by.contains(&Starter::OwnHome)
        && ladder.rungs.iter().any(|rung| {
            matches!(&rung.want, Want::Dwelling { building_type, share }
                if *building_type == work.id && whole.is_some_and(|whole| whole.id == *share))
        })
}

/// Checks who builds a home to live in, when and where.
fn check_own_homes(
    homes: &OwnHomes,
    section: &SettlementsSection,
    sections: &Sections<'_>,
) -> Result<(), FieldError> {
    if homes.classes.is_empty() {
        return Err(FieldError::new("classes", "it names no class"));
    }
    check_unique(&homes.classes, "classes")?;
    for (at, id) in homes.classes.iter().enumerate() {
        let field = format!("classes[{at}]");
        let class = sections.society.class(id, &field)?;
        // A household spends by one ladder, so the savings and the step are of the same one.
        if !ladders(class).any(saves_for_home) {
            return Err(FieldError::new(
                field,
                format!("no ladder of wants of `{id}` puts money toward a house or a new building"),
            ));
        }
        if !ladders(class).any(|ladder| {
            let mut works = section.works.iter();
            saves_for_home(ladder) && works.any(|work| seeks_own_home(ladder, work, sections))
        }) {
            return Err(FieldError::new(
                field,
                format!(
                    "no ladder of wants of `{id}` that puts money toward a home has a step that \
                     is the whole of a building type started by `own-home`"
                ),
            ));
        }
    }
    if !sections.holdings.prices_empty_property() {
        return Err(FieldError::new(
            "",
            "the price rule of `holdings.json` is not by area, so a lot or a building to clear \
             has no price",
        ));
    }
    at_least_one(&homes.months, "a number of months").map_err(|error| error.within("months"))?;
    if homes.sites.is_empty() {
        return Err(FieldError::new("sites", "it names no site"));
    }
    for (at, site) in homes.sites.iter().enumerate() {
        if homes.sites[..at].contains(site) {
            return Err(FieldError::new(
                format!("sites[{at}]"),
                format!("`{}` is given twice", site.name()),
            ));
        }
        if *site == HomeSite::Replace && !sections.holdings.sells_property() {
            return Err(FieldError::new(
                format!("sites[{at}]"),
                "no tenure's holders may sell a parcel or a dwelling, so no building to clear is \
                 bought",
            ));
        }
    }
    if homes.sitting_tenants && !homes.sites.contains(&HomeSite::Replace) {
        return Err(FieldError::new(
            "sitting_tenants",
            "no building is bought and cleared, since `replace` is not among the sites",
        ));
    }
    Ok(())
}

/// Checks what holders do with dwellings in surplus.
fn check_surplus(surplus: &Surplus, section: &SettlementsSection) -> Result<(), FieldError> {
    at_least_one(&surplus.share, "a share").map_err(|error| error.within("share"))?;
    at_most(&surplus.share, 1000, "a share").map_err(|error| error.within("share"))?;
    at_least_one(&surplus.months, "a number of months").map_err(|error| error.within("months"))?;
    if surplus.responses.is_empty() {
        return Err(FieldError::new("responses", "it names no response"));
    }
    let mut total: u32 = 0;
    for (at, response) in surplus.responses.iter().enumerate() {
        let field = format!("responses[{at}]");
        if surplus.responses[..at]
            .iter()
            .any(|earlier| earlier.response == response.response)
        {
            return Err(FieldError::new(
                format!("{field}.response"),
                format!("`{}` is given twice", response.response.name()),
            ));
        }
        if response.response == Response::Decay
            && !section.works.iter().any(|work| {
                work.upkeep.is_some()
                    && work
                        .building()
                        .is_some_and(|building| !building.shares.is_empty())
            })
        {
            return Err(FieldError::new(
                format!("{field}.response"),
                "`decay` requires a building type divided into dwellings with yearly upkeep",
            ));
        }
        at_least_one(&response.share, "a share")
            .map_err(|error| error.within(&format!("{field}.share")))?;
        total = total.saturating_add(response.share.get());
        if total > 1000 {
            return Err(FieldError::new(
                format!("{field}.share"),
                "the shares come to more than 1000",
            ));
        }
    }
    Ok(())
}

/// Checks that the private building rule and the kinds of work it starts name each other: a kind
/// built to let needs the rule, is a building type divided into dwellings, and needs a due that
/// charges rent by dwelling, whose last rate charges every dwelling, for the payback test to read;
/// the rule starts some such kind; and a kind built as an own home needs the rule to say who
/// builds one, is a building type that may be a single dwelling, and is sought by those who do.
pub(super) fn check_private_starts(
    section: &SettlementsSection,
    sections: &Sections<'_>,
) -> Result<(), FieldError> {
    let mut started = false;
    for work in &section.works {
        if !work.started_by.contains(&Starter::Private) {
            continue;
        }
        started = true;
        let field = format!("works[{}].started_by", work.id);
        if section.private_building.is_none() {
            return Err(FieldError::new(
                field,
                "it is started by the private building rule, and none is declared",
            ));
        }
        if work
            .building()
            .is_none_or(|building| building.shares.is_empty())
        {
            return Err(FieldError::new(
                field,
                format!(
                    "`{}` is started by the private building rule, and is divided into no \
                     dwellings, so no rent repays its cost",
                    work.id
                ),
            ));
        }
        let rented = sections.levies.levies.iter().any(|levy| {
            matches!(&levy.base, LevyBase::Due(due) if matches!(due.amount, DueAmount::Dwelling { .. }))
        });
        if !rented {
            return Err(FieldError::new(
                field,
                format!(
                    "`{}` is started by the private building rule, and no due charges a rent by \
                     dwelling on it, so it never repays its cost",
                    work.id
                ),
            ));
        }
    }
    if section.private_building.is_some() && !started {
        return Err(FieldError::new(
            "private_building",
            "no kind of work is started by it",
        ));
    }
    for work in &section.works {
        check_own_home_start(work, section, sections)?;
    }
    Ok(())
}

/// Checks that a kind of work started as an own home has households to build it, may be a single
/// dwelling, and is sought whole by a class that builds.
fn check_own_home_start(
    work: &WorkKind,
    section: &SettlementsSection,
    sections: &Sections<'_>,
) -> Result<(), FieldError> {
    if !work.started_by.contains(&Starter::OwnHome) {
        return Ok(());
    }
    let field = format!("works[{}].started_by", work.id);
    let rule = section.private_building.as_ref();
    let Some(homes) = rule.and_then(|rule| rule.own_homes.as_ref()) else {
        return Err(FieldError::new(
            field,
            "it is started by households that build a home to live in, and no private building \
             rule says which do",
        ));
    };
    let whole = sections.society.dwelling_shares.iter().next();
    let single = whole
        .zip(work.building())
        .is_some_and(|(whole, building)| building.has_share(&whole.id));
    if !single {
        return Err(FieldError::new(
            field,
            format!(
                "`{}` is started by households that build a home to live in, and no dwelling is \
                 the whole of it",
                work.id
            ),
        ));
    }
    let sought = homes.classes.iter().any(|id| {
        let class = sections.society.classes.get(id.as_str());
        class.is_some_and(|class| {
            ladders(class)
                .any(|ladder| saves_for_home(ladder) && seeks_own_home(ladder, work, sections))
        })
    });
    if !sought {
        return Err(FieldError::new(
            field,
            format!(
                "no class that builds a home to live in puts money toward one and seeks a whole \
                 `{}`",
                work.id
            ),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests;
