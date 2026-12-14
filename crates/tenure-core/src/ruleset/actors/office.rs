//! Offices (mechanism M36): the posts of a kind of actor that carry its functions, filled and
//! paid by rules that plain hire does not cover.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{ActorKind, ActorsSection, Context};
use crate::document::Id;
use crate::fixed::Money;
use crate::ruleset::FieldError;
use crate::ruleset::calendar::check_unique;
use crate::ruleset::goods::{GoodsSection, at_least_one, is_false};
use crate::ruleset::markets::Attachment;
use crate::ruleset::mechanisms::Declared;
use crate::ruleset::money::positive_money;
use crate::ruleset::number::Number;
use crate::ruleset::society::{Access, AgeBounds, GradeBy, Prompt, Service, Sex, SocietySection};
use crate::ruleset::switch::at_most;
use crate::ruleset::work::{Creditor, Exempted, LabourUse, Length, Period, WorkSection};

/// An office (M36): a post of an actor that carries one of its functions, such as heading it,
/// collecting, assessing, judging, keeping its stores or commanding an institutional household.
/// Its holder is a person. Its identifier is unique across the ruleset, not only within its kind
/// of actor, so that other sections name an office by its identifier alone.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Office {
    /// The office's identifier.
    pub id: Id,
    /// How many holders it has.
    pub number: OfficeNumber,
    /// Who may hold it, beyond the statuses to which it is open. Absent, anyone of those.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub eligible: Option<Eligibility>,
    /// How it is filled.
    pub filling: Filling,
    /// How long a holder holds it.
    pub term: OfficeTerm,
    /// What its holder is paid. Absent, nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pay: Option<OfficePay>,
    /// The least its holder spends of their own money in the term. Absent, nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spending: Option<Spending>,
    /// Whether the holder makes good from their own property a shortfall in what the office
    /// collects or keeps; false if absent.
    #[serde(default, skip_serializing_if = "is_false")]
    pub liable: bool,
    /// The levies (M42) it collects, each given once, its court's fines among them. Absent, none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub collects: Vec<Id>,
    /// Whether it makes the assessments (M39) of its actor's jurisdiction; false if absent.
    #[serde(default, skip_serializing_if = "is_false")]
    pub assesses: bool,
    /// The institutional households and stores it keeps, each given once. Absent, none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub keeps: Vec<Kept>,
    /// The status (M25) that holding it confers, for as long as it is held. Absent, none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<Id>,
}

impl Declared for Office {
    fn id(&self) -> &Id {
        &self.id
    }
}

/// How many holders an office has.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum OfficeNumber {
    /// A number for each actor of the kind.
    Actor {
        /// The number, at least 1.
        count: Number<u32>,
    },
    /// A number for each district, such as a ward, of the actor's jurisdiction.
    District {
        /// The number, at least 1.
        count: Number<u32>,
    },
    /// One for each so many households of the actor's jurisdiction.
    Households {
        /// The households, at least 1.
        households: Number<u32>,
    },
}

/// Who may hold an office: every condition given, at least one.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Eligibility {
    /// The classes (M27) of the households whose members may hold it, each given once. Absent,
    /// any.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub classes: Vec<Id>,
    /// The sex of those who may hold it. Absent, either.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sex: Option<Sex>,
    /// Bounds on the age in years of those who may hold it. Absent, any age.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub age: Option<AgeBounds>,
    /// The kind of actor of a body of which the holder's household is a member. Absent, none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body: Option<Id>,
    /// A lower office that the holder has held, as a step on a ladder of offices. Absent, none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub office: Option<Id>,
}

/// How an office is filled.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Filling {
    /// Appointment by the actor's head or its overlord.
    Appointment {
        /// Who appoints.
        by: Appointer,
        /// Whether the holder comes from outside, the household arriving with the appointment and
        /// leaving at the end of the term (M62); false if absent, for a resident.
        #[serde(default, skip_serializing_if = "is_false")]
        outside: bool,
    },
    /// A draw for a term among the eligible, weighted by precedence and wealth. No voting is
    /// modelled.
    Draw {},
    /// Rotation among the members of the actor, which is a body.
    Rotation {},
    /// Draft in rotation, a duty post of a labour obligation (M33) used at the office.
    Draft {
        /// The labour obligation.
        obligation: Id,
    },
    /// Inheritance.
    Inheritance {
        /// Whether the overlord confirms the heir; false if absent.
        #[serde(default, skip_serializing_if = "is_false")]
        confirmed: bool,
    },
    /// A holding (M38), which may be sold, divided or let as the tenure's rights allow.
    Holding {
        /// The tenure under which it is held.
        tenure: Id,
    },
}

/// Who appoints the holder of an office.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Appointer {
    /// The actor's head: for a body, the office its rules name as head, other than this one.
    Head,
    /// The actor's overlord.
    Overlord,
}

/// How long a holder holds an office.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum OfficeTerm {
    /// A number of months, as in a rotation.
    Months {
        /// The months, at least 1.
        months: Number<u32>,
    },
    /// A number of years.
    Years {
        /// The years, at least 1.
        years: Number<u32>,
    },
    /// The holder's life.
    Life {},
    /// At the pleasure of whoever appoints to it, for an office filled by appointment.
    Pleasure {},
}

impl OfficeTerm {
    /// Whether the term comes to an end at a time it fixes.
    #[must_use]
    pub fn ends(&self) -> bool {
        matches!(self, Self::Months { .. } | Self::Years { .. })
    }
}

/// What the holder of an office is paid: every part given, at least one.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct OfficePay {
    /// The term of hire (M31) on which the holder is paid: for a term of office, a salary or an
    /// attached income, or by the piece, fees for each act.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hire: Option<Id>,
    /// The share of what the office collects that the holder keeps, in thousandths, from 1 to
    /// 1000.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub share: Option<Number<u32>>,
}

/// The least that the holder of an office spends of their own money in the term on its purpose,
/// as purchases by their household.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Spending {
    /// The least sum, in base units of the money of account, at least 1.
    pub amount: Number<Money>,
    /// The goods (M9) it buys, such as those of games, a service or a feast, at least one, each
    /// given once, none a flow good.
    pub goods: Vec<Id>,
    /// The allowance toward it from a fund of the actor. Absent, none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allowance: Option<Allowance>,
}

/// An allowance toward the spending of the holder of an office from a fund (M37) of its actor.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Allowance {
    /// The allowance, in base units of the money of account, at least 1.
    pub amount: Number<Money>,
    /// The fund of the actor from which it is paid.
    pub fund: Id,
}

/// What an office keeps.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Kept {
    /// The institutional households (M34) of a kind that its actor keeps, which it commands.
    Household {
        /// The kind of institutional household.
        institution: Id,
    },
    /// The actor's stores (M20) of a kind.
    Store {
        /// The kind of store.
        store_kind: Id,
    },
}

impl ActorsSection {
    /// The office `id`, with the kind of actor it is declared on, or an error in the field
    /// `field` if no kind declares it.
    ///
    /// # Errors
    ///
    /// No kind of actor declares an office with the identifier `id`.
    pub fn office(&self, id: &Id, field: &str) -> Result<(&ActorKind, &Office), FieldError> {
        self.actors
            .iter()
            .find_map(|kind| kind.offices.get(id.as_str()).map(|office| (kind, office)))
            .ok_or_else(|| FieldError::new(field, format!("there is no office `{id}`")))
    }

    /// Checks that no two kinds of actor declare an office with one identifier.
    pub(super) fn check_office_ids(&self) -> Result<(), FieldError> {
        let kinds: Vec<&ActorKind> = self.actors.iter().collect();
        for (at, kind) in kinds.iter().enumerate() {
            for office in &kind.offices {
                if let Some(earlier) = kinds[..at]
                    .iter()
                    .find(|earlier| earlier.offices.get(office.id.as_str()).is_some())
                {
                    return Err(FieldError::new(
                        format!("actors[{}].offices[{}]", kind.id, office.id),
                        format!(
                            "`{}` is also an office of `{}`, and an office's identifier is unique \
                             across the ruleset",
                            office.id, earlier.id
                        ),
                    ));
                }
            }
        }
        Ok(())
    }
}

/// Checks an office of the kind of actor `kind`.
pub(super) fn check_office(
    kind: &ActorKind,
    office: &Office,
    context: &Context<'_>,
) -> Result<(), FieldError> {
    match &office.number {
        OfficeNumber::Actor { count } | OfficeNumber::District { count } => {
            at_least_one(count, "a number of holders")
                .map_err(|error| error.within("number.count"))?;
        }
        OfficeNumber::Households { households } => {
            at_least_one(households, "a number of households")
                .map_err(|error| error.within("number.households"))?;
        }
    }
    if let Some(eligible) = &office.eligible {
        check_eligibility(office, eligible, context).map_err(|error| error.within("eligible"))?;
    }
    check_filling(kind, office, context).map_err(|error| error.within("filling"))?;
    match &office.term {
        OfficeTerm::Months { months } => {
            at_least_one(months, "a number of months")
                .map_err(|error| error.within("term.months"))?;
        }
        OfficeTerm::Years { years } => {
            at_least_one(years, "a number of years").map_err(|error| error.within("term.years"))?;
        }
        OfficeTerm::Pleasure {} if !matches!(office.filling, Filling::Appointment { .. }) => {
            return Err(FieldError::new(
                "term",
                "the office is held at the pleasure of whoever appoints to it, and it is not \
                 filled by appointment",
            ));
        }
        OfficeTerm::Life {} | OfficeTerm::Pleasure {} => {}
    }
    if let Some(pay) = &office.pay {
        check_pay(office, pay, context.work).map_err(|error| error.within("pay"))?;
    }
    if let Some(spending) = &office.spending {
        check_spending(kind, spending, context.goods).map_err(|error| error.within("spending"))?;
    }
    check_unique(&office.collects, "collects")?;
    if office.liable && office.collects.is_empty() && office.keeps.is_empty() {
        return Err(FieldError::new(
            "liable",
            "the holder makes good a shortfall in what the office collects or keeps, and it \
             collects and keeps nothing",
        ));
    }
    for (at, kept) in office.keeps.iter().enumerate() {
        let field = format!("keeps[{at}]");
        if office.keeps[..at].contains(kept) {
            return Err(FieldError::new(field, "it is given twice"));
        }
        check_kept(kind, kept, context).map_err(|error| error.within(&field))?;
    }
    if let Some(status) = &office.status {
        let declared = context.society.status(status, "status")?;
        if declared.bondable {
            return Err(FieldError::new(
                "status",
                format!("`{status}` is bondable, and holding an office confers no bond"),
            ));
        }
        let barred = match &declared.offices {
            Some(Access::Open(open)) => !open.contains(&office.id),
            Some(Access::Closed(closed)) => closed.contains(&office.id),
            None => false,
        };
        if barred {
            return Err(FieldError::new(
                "status",
                format!(
                    "`{status}` is barred from the office, so holding the office cannot confer it"
                ),
            ));
        }
    }
    Ok(())
}

fn check_eligibility(
    office: &Office,
    eligible: &Eligibility,
    context: &Context<'_>,
) -> Result<(), FieldError> {
    if *eligible == Eligibility::default() {
        return Err(FieldError::new("", "it gives no condition"));
    }
    check_unique(&eligible.classes, "classes")?;
    for (at, class) in eligible.classes.iter().enumerate() {
        context.society.class(class, &format!("classes[{at}]"))?;
    }
    if let Some(age) = &eligible.age {
        age.check("may hold the office")
            .map_err(|error| error.within("age"))?;
    }
    if let Some(body) = &eligible.body {
        context.actors.body(body, "body")?;
    }
    if let Some(lower) = &eligible.office {
        context.actors.office(lower, "office")?;
        // Follow the ladder of offices down from this one, which ends unless it comes back.
        let mut step = lower;
        for _ in 0..=context
            .actors
            .actors
            .iter()
            .map(|kind| kind.offices.len())
            .sum::<usize>()
        {
            if *step == office.id {
                return Err(FieldError::new(
                    "office",
                    format!(
                        "`{lower}` needs `{}` to have been held, by way of the offices below it, \
                         so neither can be held first",
                        office.id
                    ),
                ));
            }
            let Some(next) = context
                .actors
                .office(step, "office")
                .ok()
                .and_then(|(_, below)| below.eligible.as_ref())
                .and_then(|eligible| eligible.office.as_ref())
            else {
                break;
            };
            step = next;
        }
    }
    Ok(())
}

fn check_filling(
    kind: &ActorKind,
    office: &Office,
    context: &Context<'_>,
) -> Result<(), FieldError> {
    match &office.filling {
        Filling::Appointment {
            by: Appointer::Head,
            ..
        } if kind.is_body() => match kind.rules.as_ref().and_then(|rules| rules.head.as_ref()) {
            None => Err(FieldError::new(
                "by",
                format!(
                    "the body `{}` has no head in its rules, so no head appoints",
                    kind.id
                ),
            )),
            Some(head) if *head == office.id => Err(FieldError::new(
                "by",
                "the office heads the body, so it is not appointed by its head",
            )),
            Some(_) => Ok(()),
        },
        Filling::Rotation {} if !kind.is_body() => Err(FieldError::new(
            "",
            format!(
                "the office rotates among the members of `{}`, which has none",
                kind.id
            ),
        )),
        Filling::Draft { obligation } => {
            let declared = context
                .work
                .labour_obligations
                .get(obligation.as_str())
                .ok_or_else(|| {
                    FieldError::new(
                        "obligation",
                        format!("there is no labour obligation `{obligation}`"),
                    )
                })?;
            let used_here =
                matches!(&declared.use_, LabourUse::Office { office: used } if *used == office.id);
            if declared.keep.is_some() || !used_here {
                return Err(FieldError::new(
                    "obligation",
                    format!(
                        "the office is filled by draft from `{obligation}`, which owes no days \
                         used at it"
                    ),
                ));
            }
            Ok(())
        }
        _ => Ok(()),
    }
}

fn check_pay(office: &Office, pay: &OfficePay, work: &WorkSection) -> Result<(), FieldError> {
    if *pay == OfficePay::default() {
        return Err(FieldError::new("", "it gives no pay"));
    }
    if let Some(hire) = &pay.hire {
        let term = work.term_of_hire(hire, "hire")?;
        let fits = matches!(term.period, Period::Piece {})
            || matches!(term.period.length(), Some(Length::Office {}));
        if !fits {
            return Err(FieldError::new(
                "hire",
                format!(
                    "`{hire}` is neither for a term of office nor by the piece, so it does not pay \
                     the holder of an office"
                ),
            ));
        }
    }
    if let Some(share) = &pay.share {
        at_least_one(share, "a share").map_err(|error| error.within("share"))?;
        at_most(share, 1000, "a share in thousandths").map_err(|error| error.within("share"))?;
        if office.collects.is_empty() {
            return Err(FieldError::new(
                "share",
                "the holder keeps a share of what the office collects, and it collects nothing",
            ));
        }
    }
    Ok(())
}

fn check_spending(
    kind: &ActorKind,
    spending: &Spending,
    goods: &GoodsSection,
) -> Result<(), FieldError> {
    positive_money(&spending.amount, "a sum").map_err(|error| error.within("amount"))?;
    if spending.goods.is_empty() {
        return Err(FieldError::new("goods", "the holder spends on no goods"));
    }
    check_bought(&spending.goods, goods, "goods")?;
    if let Some(allowance) = &spending.allowance {
        positive_money(&allowance.amount, "an allowance")
            .map_err(|error| error.within("allowance.amount"))?;
        kind.fund(&allowance.fund, "allowance.fund")?;
    }
    Ok(())
}

/// Checks goods bought at market, in the list `field`: each declared, given once, and not a flow
/// good.
pub(super) fn check_bought(
    list: &[Id],
    goods: &GoodsSection,
    field: &str,
) -> Result<(), FieldError> {
    check_unique(list, field)?;
    for (at, good) in list.iter().enumerate() {
        let field = format!("{field}[{at}]");
        let declared = goods.good(good, &field)?;
        if declared.is_flow() {
            return Err(FieldError::new(
                field,
                format!("`{good}` is a flow good, which is not bought at market"),
            ));
        }
    }
    Ok(())
}

fn check_kept(kind: &ActorKind, kept: &Kept, context: &Context<'_>) -> Result<(), FieldError> {
    match kept {
        Kept::Household { institution } => {
            let declared = context.work.institution_kind(institution, "institution")?;
            if declared.keeper.as_ref() != Some(&kind.id) {
                return Err(FieldError::new(
                    "institution",
                    format!(
                        "`{institution}` is not kept by `{}`, so its office does not command it",
                        kind.id
                    ),
                ));
            }
        }
        Kept::Store { store_kind } => {
            let declared = context.markets.store_kind(store_kind, "store_kind")?;
            let households_only = declared.attached.iter().all(|place| {
                matches!(
                    place,
                    Attachment::Dwelling { .. } | Attachment::RuralUnit {}
                )
            });
            if households_only {
                return Err(FieldError::new(
                    "store_kind",
                    format!(
                        "stores of `{store_kind}` lie only in households' dwellings and rural \
                         units, so an actor has none for the office to keep"
                    ),
                ));
            }
        }
    }
    Ok(())
}

impl ActorsSection {
    /// Resolves the offices that `society.json` names: those open or closed to statuses, those
    /// whose holders' households a class's grades place, and those whose end prompts a
    /// transition, none of which is held for life, and each of which, where a transition at the
    /// end of a term served gives no years, has a term that ends.
    pub(super) fn resolve_society_offices(
        &self,
        society: &SocietySection,
    ) -> Result<(), FieldError> {
        let offices = |ids: &[Id], field: &str| {
            ids.iter()
                .enumerate()
                .try_for_each(|(at, id)| self.office(id, &format!("{field}[{at}]")).map(|_| ()))
        };
        for status in &society.statuses {
            let field = format!("statuses[{}].offices", status.id);
            match &status.offices {
                Some(Access::Open(ids)) => offices(ids, &format!("{field}.open"))?,
                Some(Access::Closed(ids)) => offices(ids, &format!("{field}.closed"))?,
                None => {}
            }
        }
        for class in &society.classes {
            for grade in &class.grades {
                if let Some(GradeBy::Office { office }) = &grade.by {
                    self.office(
                        office,
                        &format!("classes[{}].grades[{}].by.office", class.id, grade.id),
                    )?;
                }
            }
        }
        for transition in &society.transitions {
            let field = format!("transitions[{}].prompt", transition.id);
            match &transition.prompt {
                Prompt::OfficeEnded { office } => {
                    let field = format!("{field}.office");
                    let (_, declared) = self.office(office, &field)?;
                    if matches!(declared.term, OfficeTerm::Life {}) {
                        return Err(FieldError::new(
                            field,
                            format!(
                                "`{office}` is held for life, so the holder's term in it ends only \
                                 at their death"
                            ),
                        ));
                    }
                }
                Prompt::Served {
                    service: Service::Office { office },
                    years,
                } => {
                    let field = format!("{field}.service.office");
                    let (_, declared) = self.office(office, &field)?;
                    if years.is_none() && !declared.term.ends() {
                        return Err(FieldError::new(
                            field,
                            format!(
                                "the transition comes at the end of a term of `{office}`, which \
                                 has none that ends, so the transition gives the years served"
                            ),
                        ));
                    }
                }
                _ => {}
            }
        }
        Ok(())
    }

    /// Resolves the offices that `work.json` names: those whose holders labour obligations
    /// exempt, those to whose holders they are owed, and those they are used at; and the terms
    /// of hire for a term of office, each of which is the pay of an office, and gives the days
    /// on which it is paid where an office it pays is held for no fixed term.
    pub(super) fn resolve_work_offices(&self, work: &WorkSection) -> Result<(), FieldError> {
        for obligation in &work.labour_obligations {
            let field = format!("labour_obligations[{}]", obligation.id);
            for (at, exemption) in obligation.exemptions.iter().enumerate() {
                if let Exempted::Office { office } = &exemption.by {
                    self.office(office, &format!("{field}.exemptions[{at}].by.office"))?;
                }
            }
            if let Creditor::Office { office } = &obligation.creditor {
                self.office(office, &format!("{field}.creditor.office"))?;
            }
            if let LabourUse::Office { office } = &obligation.use_ {
                self.office(office, &format!("{field}.use.office"))?;
            }
        }
        for term in &work.terms_of_hire {
            if !matches!(term.period.length(), Some(Length::Office {})) {
                continue;
            }
            let field = format!("terms_of_hire[{}].period.length", term.id);
            let paid: Vec<&Office> = self
                .actors
                .iter()
                .flat_map(|kind| kind.offices.iter())
                .filter(|office| {
                    office
                        .pay
                        .as_ref()
                        .is_some_and(|pay| pay.hire.as_ref() == Some(&term.id))
                })
                .collect();
            if paid.is_empty() {
                return Err(FieldError::new(
                    field,
                    format!(
                        "`{}` is for a term of office, and no office pays its holder on it",
                        term.id
                    ),
                ));
            }
            let unending = paid.iter().find(|office| !office.term.ends());
            if let Some(office) = unending
                && term.pay.as_ref().is_some_and(|pay| pay.paid.is_none())
            {
                return Err(FieldError::new(
                    format!("terms_of_hire[{}].pay.paid", term.id),
                    format!(
                        "`{}` is held for no fixed term, so a term of it gives the days on which \
                         its pay is paid",
                        office.id
                    ),
                ));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
