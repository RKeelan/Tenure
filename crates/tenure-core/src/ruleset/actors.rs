//! Corporate actors (mechanisms M35 to M37): the kinds of actor (M35), each with the members and
//! rules of a body, the authorisation it needs, its offices (M36) and its funds (M37).
//! `docs/specs/ruleset.md` specifies the encoding.
//!
//! The section is checked after the section of work, so the kinds of actor, offices and funds that
//! earlier sections name are resolved against it in the final pass, by the `resolve_` methods of
//! [`ActorsSection`].

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::FieldError;
use super::calendar::Calendar;
use super::calendar::check_unique;
use super::goods::{Favoured, GoodsSection, Others, Place};
use super::markets::{MarketsSection, Owner};
use super::mechanisms::{Declarations, Declared};
use super::money::MoneySection;
use super::obligation::TermsContext;
use super::production::{ProductionSection, RightHolders};
use super::society::{Ladder, Payee, Prompt, SocietySection, Want};
use super::switch::{SwitchCondition, Switches};
use super::work::{Attached, Creditor, Funding, LabourSource, Lodging, WorkSection};
use crate::document::Id;

mod body;
mod fund;
mod office;

use body::check_rules;
pub use body::{
    Apprentices, BodyRules, Consent, Defaulted, Entry, Joint, Key, LandRules, Letting, PlaceInput,
    Places, Reallotment, WorkRules,
};
use fund::check_fund;
pub use fund::{Charge, ChargeAmount, Fund, Purpose, Reserve, Restriction, Revenue, SurplusStep};
use office::check_office;
pub use office::{
    Allowance, Appointer, Eligibility, Filling, Kept, Office, OfficeNumber, OfficePay, OfficeTerm,
    Spending,
};

/// The sections that the rules, offices and funds of a kind of actor are checked against.
pub(super) struct Context<'a> {
    pub actors: &'a ActorsSection,
    pub switches: &'a Switches,
    pub calendar: &'a Calendar,
    pub goods: &'a GoodsSection,
    pub markets: &'a MarketsSection,
    pub production: &'a ProductionSection,
    pub society: &'a SocietySection,
    pub work: &'a WorkSection,
}

/// The section's kinds of actor (M35).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ActorsSection {
    /// The kinds of actor (M35), such as a crown, a commune, a lord, a religious house or a
    /// guild.
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub actors: Declarations<ActorKind>,
}

/// A kind of actor (M35): a ruler, a state, a lord, a religious house, a trust, or a body with
/// members, such as a craft, a village, a ward or a fraternity.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ActorKind {
    /// The kind's identifier.
    pub id: Id,
    /// The members of each actor of the kind, which make it a body. Absent, it has none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub members: Option<Members>,
    /// The rules of each body of the kind, for a kind with members. Absent, it has none beyond
    /// its members.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rules: Option<BodyRules>,
    /// Whether an actor of the kind needs its overlord's authorisation, and when those without it
    /// are dissolved. Absent, it needs none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub authorisation: Option<Authorisation>,
    /// The offices (M36) of each actor of the kind. Absent, none.
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub offices: Declarations<Office>,
    /// The funds (M37) of each actor of the kind. Absent, none.
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub funds: Declarations<Fund>,
    /// The band of wealth, declared in `society.json`, that buildings built for an actor of the
    /// kind have. Absent, none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wealth_band: Option<Id>,
}

/// The authorisation that an actor of a kind needs from its overlord.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Authorisation {
    /// The switch values under which the actors of the kind without authorisation are
    /// dissolved. Absent, they are never dissolved, and authorisation is a record only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dissolved: Option<SwitchCondition>,
}

impl Declared for ActorKind {
    fn id(&self) -> &Id {
        &self.id
    }
}

/// The members of a body: households, by what makes them members of each body of the kind.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Members {
    /// The households of the practitioners of occupations (M30) in its jurisdiction, as a
    /// craft's are.
    Occupations {
        /// The occupations, at least one, each given once.
        occupations: Vec<Id>,
    },
    /// The households of the holders of a status (M25) in its jurisdiction.
    Status {
        /// The status.
        status: Id,
    },
    /// The households that hold under a tenure (M38) in its jurisdiction, as a village's are.
    Holders {
        /// The tenure.
        tenure: Id,
    },
    /// Every household resident in its jurisdiction, as a ward's are.
    Residents {},
    /// The households that join it by choice, at a rung of their ladder of wants (M28) that
    /// pays its dues, as a fraternity's do.
    Choice {},
}

impl ActorKind {
    /// Whether the actors of the kind are bodies, with members.
    #[must_use]
    pub fn is_body(&self) -> bool {
        self.members.is_some()
    }
}

impl ActorsSection {
    /// The declared kind of actor `id`, or an error in the field `field` if there is none.
    ///
    /// # Errors
    ///
    /// No kind of actor is declared with the identifier `id`.
    pub fn actor_kind(&self, id: &Id, field: &str) -> Result<&ActorKind, FieldError> {
        self.actors
            .get(id.as_str())
            .ok_or_else(|| FieldError::new(field, format!("there is no kind of actor `{id}`")))
    }

    /// The declared kind of actor `id`, which is a body, or an error in the field `field`.
    ///
    /// # Errors
    ///
    /// No kind of actor is declared with the identifier `id`, or it has no members.
    pub fn body(&self, id: &Id, field: &str) -> Result<&ActorKind, FieldError> {
        let kind = self.actor_kind(id, field)?;
        if kind.is_body() {
            Ok(kind)
        } else {
            Err(FieldError::new(
                field,
                format!("the kind of actor `{id}` has no members, so it is not a body"),
            ))
        }
    }

    /// Checks the section against the sections checked before it: the section of society,
    /// whose statuses bodies' members hold and bodies and offices confer, whose classes may hold
    /// offices, whose bands of wealth kinds fall in and whose ladders of wants pay the dues of
    /// bodies joined by choice; the section of work, whose occupations bodies' members
    /// practise, and whose terms of hire, labour obligations and kinds of institutional household
    /// offices name; the section of goods, whose goods offices and funds spend on; the section
    /// of markets, whose kinds of store offices keep and whose stockholding rules give funds
    /// their stocks; the calendar, on whose marks funds spend and bodies close; and
    /// the switches, which dissolve actors without authorisation and scale the places of bodies.
    /// Funds also name the kinds of establishment of the section of work, whose takings they
    /// receive, and bodies' places the goods of the section of goods, and bodies' reallotments
    /// the kinds of land of the section of production.
    ///
    /// # Errors
    ///
    /// The first field found that breaks a rule, with its path from the top of the file: each
    /// kind's members, band of wealth, rules and authorisation, then that no two kinds declare an
    /// office with one identifier, then each kind's offices, then each kind's funds, and then the
    /// revenues assigned to each kind's funds.
    pub fn validate(
        &self,
        terms: &TermsContext<'_>,
        production: &ProductionSection,
        markets: &MarketsSection,
        society: &SocietySection,
        work: &WorkSection,
    ) -> Result<(), FieldError> {
        let switches = terms.switches;
        let context = Context {
            actors: self,
            switches,
            calendar: terms.calendar,
            goods: terms.goods,
            markets,
            production,
            society,
            work,
        };
        for kind in &self.actors {
            let within = |error: FieldError| error.within(&format!("actors[{}]", kind.id));
            check_members(kind, society, work).map_err(within)?;
            if let Some(band) = &kind.wealth_band {
                society.wealth_band(band, "wealth_band").map_err(within)?;
            }
            if let Some(rules) = &kind.rules {
                check_rules(kind, rules, &context)
                    .map_err(|error| within(error.within("rules")))?;
            }
            if let Some(dissolved) = kind
                .authorisation
                .as_ref()
                .and_then(|authorisation| authorisation.dissolved.as_ref())
            {
                dissolved
                    .check(switches)
                    .map_err(|error| within(error.within("authorisation.dissolved")))?;
            }
        }
        self.check_office_ids()?;
        for kind in &self.actors {
            for office in &kind.offices {
                check_office(kind, office, &context).map_err(|error| {
                    error.within(&format!("actors[{}].offices[{}]", kind.id, office.id))
                })?;
            }
        }
        for kind in &self.actors {
            let within = |error: FieldError| error.within(&format!("actors[{}]", kind.id));
            for fund in &kind.funds {
                check_fund(kind, fund, &context)
                    .map_err(|error| within(error.within(&format!("funds[{}]", fund.id))))?;
            }
        }
        for kind in &self.actors {
            Self::check_revenues(kind)
                .map_err(|error| error.within(&format!("actors[{}]", kind.id)))?;
        }
        Ok(())
    }

    /// Resolves the kinds of actor that act on the switches' triggers in `time.json`.
    ///
    /// # Errors
    ///
    /// The first that is not declared, with its path from the top of `time.json`.
    pub fn resolve_time(&self, switches: &Switches) -> Result<(), FieldError> {
        for switch in switches {
            for trigger in &switch.triggers {
                self.actor_kind(
                    &trigger.actor_kind,
                    &format!(
                        "switches[{}].triggers[{}].actor_kind",
                        switch.id, trigger.id
                    ),
                )?;
            }
        }
        Ok(())
    }

    /// Resolves the kinds of actor that `money.json` names: those in whose establishments alone
    /// a mint's recipe is worked, and those that post rate tables.
    ///
    /// # Errors
    ///
    /// The first that is not declared, with its path from the top of `money.json`.
    pub fn resolve_money(&self, money: &MoneySection) -> Result<(), FieldError> {
        for mint in &money.mints {
            self.actor_kind(&mint.actor_kind, &format!("mints[{}].actor_kind", mint.id))?;
        }
        for table in &money.rate_tables.tables {
            if let Some(poster) = &table.posted_by {
                self.actor_kind(
                    poster,
                    &format!("rate_tables.tables[{}].posted_by", table.id),
                )?;
            }
        }
        Ok(())
    }

    /// Resolves the kinds of actor that restrictions name in `goods.json`: those in whose
    /// jurisdiction they apply, the bodies whose members they favour, and those whose funds
    /// receive their fees, with the funds.
    ///
    /// # Errors
    ///
    /// The first kind of actor or fund that is not declared, or a body that has no members, with
    /// its path from the top of `goods.json`.
    pub fn resolve_goods(&self, goods: &GoodsSection) -> Result<(), FieldError> {
        for restriction in &goods.restrictions {
            let within =
                |error: FieldError| error.within(&format!("restrictions[{}]", restriction.id));
            if let Place::Jurisdiction { actor_kind } = &restriction.place {
                self.actor_kind(actor_kind, "place.actor_kind")
                    .map_err(within)?;
            }
            for (at, favoured) in restriction.favoured.iter().enumerate() {
                if let Favoured::Members { actor_kind } = favoured {
                    self.body(actor_kind, &format!("favoured[{at}].actor_kind"))
                        .map_err(within)?;
                }
            }
            if let Others::Fee { payee, .. } = &restriction.others {
                self.fund(
                    &payee.actor_kind,
                    &payee.fund,
                    "others.payee.actor_kind",
                    "others.payee.fund",
                )
                .map_err(within)?;
            }
        }
        Ok(())
    }

    /// Resolves the kinds of actor that common rights name in `production.json`: the bodies
    /// whose members hold them, and those whose funds receive their dues, with the funds.
    ///
    /// # Errors
    ///
    /// The first kind of actor or fund that is not declared, or a body that has no members, with
    /// its path from the top of `production.json`.
    pub fn resolve_production(&self, production: &ProductionSection) -> Result<(), FieldError> {
        for right in &production.common_rights {
            let within = |error: FieldError| error.within(&format!("common_rights[{}]", right.id));
            if let RightHolders::Members { actor_kind } = &right.holders {
                self.body(actor_kind, "holders.actor_kind")
                    .map_err(within)?;
            }
            if let Some(due) = &right.due {
                self.fund(
                    &due.payee.actor_kind,
                    &due.payee.fund,
                    "due.payee.actor_kind",
                    "due.payee.fund",
                )
                .map_err(within)?;
            }
        }
        Ok(())
    }

    /// Resolves the kinds of actor that `markets.json` names: those in whose jurisdiction a
    /// form of market's sale-only rule holds, those that set bounds on prices, the owners of
    /// funds under stockholding rules, those in whose jurisdiction a mode of carriage is
    /// forbidden, and those whose orders consignments are; and the funds of stockholding rules'
    /// owners, and the funds whose goods consignments move, to which they pay their proceeds and
    /// from which their depots buy, each a fund of the consignment's kind of actor.
    ///
    /// # Errors
    ///
    /// The first kind of actor or fund that is not declared, with its path from the top of
    /// `markets.json`.
    pub fn resolve_markets(&self, markets: &MarketsSection) -> Result<(), FieldError> {
        for form in &markets.forms {
            if let Some(sale_only) = &form.sale_only {
                self.actor_kind(
                    &sale_only.actor_kind,
                    &format!("forms[{}].sale_only.actor_kind", form.id),
                )?;
            }
        }
        for (at, price) in markets.prices.iter().enumerate() {
            for (index, bound) in price.bounds.iter().enumerate() {
                self.actor_kind(
                    &bound.actor_kind,
                    &format!("prices[{at}].bounds[{index}].actor_kind"),
                )?;
            }
        }
        if let Some(stockholding) = &markets.stockholding {
            for rule in &stockholding.rules {
                if let Owner::Fund { actor_kind, fund } = &rule.owner {
                    let field = format!("stockholding.rules[{}].owner", rule.id);
                    self.fund(
                        actor_kind,
                        fund,
                        &format!("{field}.actor_kind"),
                        &format!("{field}.fund"),
                    )?;
                }
            }
        }
        if let Some(carriage) = &markets.carriage {
            for mode in &carriage.modes {
                for (at, ban) in mode.forbidden.iter().enumerate() {
                    self.actor_kind(
                        &ban.actor_kind,
                        &format!("carriage.modes[{}].forbidden[{at}].actor_kind", mode.id),
                    )?;
                }
            }
        }
        for consignment in &markets.consignments {
            let field = format!("consignments[{}]", consignment.id);
            let kind = self.actor_kind(&consignment.actor_kind, &format!("{field}.actor_kind"))?;
            kind.fund(&consignment.fund, &format!("{field}.fund"))?;
            if let Some(proceeds) = &consignment.proceeds {
                kind.fund(proceeds, &format!("{field}.proceeds"))?;
            }
            for (at, depot) in consignment.depots.iter().enumerate() {
                if let Some(purchase) = &depot.purchase {
                    kind.fund(
                        &purchase.fund,
                        &format!("{field}.depots[{at}].purchase.fund"),
                    )?;
                }
            }
        }
        Ok(())
    }

    /// Resolves the kinds of actor that `society.json` names: the bodies through which statuses'
    /// levies and orders pass; those for which an establishment works, those that grant and those
    /// whose funds receive payments, with the funds, in transitions; the bodies whose dues rungs
    /// of ladders of wants pay, which households join by choice; and
    /// the funds at which claims under bonds' prices and transitions' payments are redeemed, each
    /// of which some kind of actor declares. Then it resolves the offices that the section names.
    ///
    /// # Errors
    ///
    /// The first kind of actor or fund that is not declared, a body that has no members, dues paid
    /// to a body that households do not join by choice, a transition at the end of a term in an
    /// office held for life, or one at the end of a term served in an office whose term does not
    /// end that gives no years, with its path from the top of `society.json`.
    pub fn resolve_society(&self, society: &SocietySection) -> Result<(), FieldError> {
        for bond in &society.bonds {
            if let Some(price) = &bond.price {
                self.resolve_redemption(&price.terms, &format!("bonds[{}].price.terms", bond.id))?;
            }
        }
        for status in &society.statuses {
            if let Some(body) = &status.body {
                self.body(body, &format!("statuses[{}].body", status.id))?;
            }
        }
        for transition in &society.transitions {
            let within =
                |error: FieldError| error.within(&format!("transitions[{}]", transition.id));
            match &transition.prompt {
                Prompt::Establishment {
                    actor: Some(actor), ..
                }
                | Prompt::Grant { actor, .. } => {
                    self.actor_kind(actor, "prompt.actor").map_err(within)?;
                }
                _ => {}
            }
            if let Some(payment) = &transition.payment {
                if let Payee::Fund { actor, fund } = &payment.payee {
                    self.fund(actor, fund, "payment.payee.actor", "payment.payee.fund")
                        .map_err(within)?;
                }
                self.resolve_redemption(&payment.terms, "payment.terms")
                    .map_err(within)?;
            }
        }
        for class in &society.classes {
            let within = |error: FieldError| error.within(&format!("classes[{}]", class.id));
            if let Some(ladder) = &class.ladder {
                self.resolve_ladder(ladder)
                    .map_err(|error| within(error.within("ladder")))?;
            }
            for grade in &class.grades {
                if let Some(ladder) = &grade.ladder {
                    self.resolve_ladder(ladder).map_err(|error| {
                        within(error.within(&format!("grades[{}].ladder", grade.id)))
                    })?;
                }
            }
        }
        self.resolve_society_offices(society)
    }

    /// Resolves the bodies whose dues the rungs of a ladder of wants pay, each of which
    /// households join by choice.
    fn resolve_ladder(&self, ladder: &Ladder) -> Result<(), FieldError> {
        for rung in &ladder.rungs {
            if let Want::Dues { actor, .. } = &rung.want {
                let field = format!("rungs[{}].want.actor", rung.id);
                let body = self.body(actor, &field)?;
                if !matches!(body.members, Some(Members::Choice {})) {
                    return Err(FieldError::new(
                        field,
                        format!(
                            "a household pays dues at a rung to a body it joins by choice, and \
                             households do not join `{actor}` by choice"
                        ),
                    ));
                }
            }
        }
        Ok(())
    }

    /// Resolves the kinds of actor that `work.json` names: the bodies whose membership
    /// occupations require, each a body of the occupation's practitioners; those whose funds give
    /// attached incomes to terms of hire, with the funds; the actors in whose jurisdiction, bodies
    /// of whose membership, and grantors of whose grants labour obligations arise, and those to
    /// which they are owed; and the keepers of kinds of institutional household, with the
    /// keeper's funds of their endowments and their funding, and the actors that owe them
    /// lodging; and the funds at which claims under terms of hire's pay are redeemed, each of
    /// which some kind of actor declares. Then it resolves the offices that the section names,
    /// and the terms of hire for a term of office.
    ///
    /// # Errors
    ///
    /// The first kind of actor or fund that is not declared, a body that has no members, a body
    /// that an occupation requires and whose members are not its practitioners, a term of hire
    /// for a term of office that no office pays on, or one that an office held for no fixed
    /// term pays on and that gives no days of payment, with its path from the top of `work.json`.
    pub fn resolve_work(&self, work: &WorkSection) -> Result<(), FieldError> {
        for occupation in &work.occupations {
            if let Some(body) = &occupation.body {
                let field = format!("occupations[{}].body", occupation.id);
                let kind = self.body(body, &field)?;
                let practised = matches!(
                    &kind.members,
                    Some(Members::Occupations { occupations }) if occupations.contains(&occupation.id)
                );
                if !practised {
                    return Err(FieldError::new(
                        field,
                        format!(
                            "the members of `{body}` are not the practitioners of `{}`, so \
                             practising it cannot require membership of `{body}`",
                            occupation.id
                        ),
                    ));
                }
            }
        }
        for term in &work.terms_of_hire {
            let field = format!("terms_of_hire[{}]", term.id);
            if let Some(Attached::Fund { actor, fund }) = &term.attached {
                self.fund(
                    actor,
                    fund,
                    &format!("{field}.attached.actor"),
                    &format!("{field}.attached.fund"),
                )?;
            }
            if let Some(pay) = &term.pay {
                self.resolve_redemption(&pay.terms, &format!("{field}.pay.terms"))?;
            }
        }
        for obligation in &work.labour_obligations {
            let within =
                |error: FieldError| error.within(&format!("labour_obligations[{}]", obligation.id));
            match &obligation.source {
                LabourSource::Residence { actor_kind } => {
                    self.actor_kind(actor_kind, "source.actor_kind")
                        .map_err(within)?;
                }
                LabourSource::Body { actor_kind } => {
                    self.body(actor_kind, "source.actor_kind").map_err(within)?;
                }
                LabourSource::Grant { actor } => {
                    self.actor_kind(actor, "source.actor").map_err(within)?;
                }
                _ => {}
            }
            if let Creditor::Actor { actor_kind } = &obligation.creditor {
                self.actor_kind(actor_kind, "creditor.actor_kind")
                    .map_err(within)?;
            }
        }
        for kind in &work.institutional_households {
            let within =
                |error: FieldError| error.within(&format!("institutional_households[{}]", kind.id));
            if let Some(keeper) = &kind.keeper {
                let keeper = self.actor_kind(keeper, "keeper").map_err(within)?;
                if let Some(endowment) = kind
                    .support
                    .as_ref()
                    .and_then(|support| support.endowment.as_ref())
                {
                    keeper
                        .fund(endowment, "support.endowment")
                        .map_err(within)?;
                }
                if let Some(Funding::Keeper { fund }) = kind
                    .presence
                    .as_ref()
                    .and_then(|presence| presence.funding.as_ref())
                {
                    keeper.fund(fund, "presence.funding.fund").map_err(within)?;
                }
            }
            if let Some(presence) = &kind.presence {
                for (at, lodging) in presence.lodging.iter().enumerate() {
                    if let Lodging::Hosts(hosts) = lodging
                        && let Some(actor_kind) = &hosts.actor_kind
                    {
                        self.actor_kind(actor_kind, &format!("presence.lodging[{at}].actor_kind"))
                            .map_err(within)?;
                    }
                }
            }
        }
        self.resolve_work_offices(work)
    }
}

/// Checks the members of a kind of actor: the occupations they practise, at least one, each
/// declared and given once; the status they hold, which is declared; and, for a body that
/// households join by choice, a rung of a ladder of wants that pays its dues.
fn check_members(
    kind: &ActorKind,
    society: &SocietySection,
    work: &WorkSection,
) -> Result<(), FieldError> {
    match &kind.members {
        Some(Members::Occupations { occupations }) => {
            if occupations.is_empty() {
                return Err(FieldError::new(
                    "members.occupations",
                    "the body has no occupation whose practitioners are its members",
                ));
            }
            check_unique(occupations, "members.occupations")?;
            for (at, occupation) in occupations.iter().enumerate() {
                work.occupation(occupation, &format!("members.occupations[{at}]"))?;
            }
        }
        Some(Members::Status { status }) => {
            society.status(status, "members.status")?;
        }
        Some(Members::Choice {}) => {
            let ladders = society.classes.iter().flat_map(|class| {
                class.ladder.iter().chain(
                    class
                        .grades
                        .iter()
                        .filter_map(|grade| grade.ladder.as_ref()),
                )
            });
            let joined = ladders
                .flat_map(|ladder| ladder.rungs.iter())
                .any(|rung| matches!(&rung.want, Want::Dues { actor, .. } if *actor == kind.id));
            if !joined {
                return Err(FieldError::new(
                    "members",
                    "households join the body by choice at a rung that pays its dues, and no \
                     ladder of wants has one",
                ));
            }
        }
        Some(Members::Holders { .. } | Members::Residents {}) | None => {}
    }
    Ok(())
}

#[cfg(test)]
pub(crate) mod tests;
