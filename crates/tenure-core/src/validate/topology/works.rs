//! The document's kinds of work, resolved against the ruleset's `settlements.json`: a
//! structure's kind, a kind of work that stands on a parcel, with the materials of its roof and
//! walls, which its building type allows; a fortification's kind, a fortification; the kinds
//! of point works on a parcel; and the
//! shares of the dwellings and the kinds of the establishments in a structure, which its kind of
//! work lists.

use super::{
    Context, ESTABLISHMENT_NOT_HOUSED, KIND_OF_WORK_MISPLACED, MATERIAL_NOT_ALLOWED,
    SHARE_NOT_IN_BUILDING_TYPE, UNKNOWN_RULESET_KEY, count, error, subject_capitalised,
};
use crate::document::Id;
use crate::finding::Finding;
use crate::layers::RulesetKey;
use crate::layers::cadastre::PointWork;
use crate::layers::structures::{Structure, StructureRow};
use crate::ruleset::Ruleset;
use crate::ruleset::settlements::{Part, WorkForm, WorkKind};
use crate::table::Handle;

/// What a form of work is, as a message says it.
fn form_name(form: &WorkForm) -> &'static str {
    match form {
        WorkForm::Building(_) => "a building type",
        WorkForm::Ground { .. } => "open ground",
        WorkForm::Segment {} => "a work on a street segment",
        WorkForm::Leg {} => "a work on a route leg",
        WorkForm::Fortification {} => "a fortification",
        WorkForm::Water {} => "a water feature",
        WorkForm::Point {} => "a work at a point",
    }
}

/// The message for a key in `field` that `settlements.json` does not declare among its `what`.
fn unknown(subject: &str, field: &str, key: &str, what: &str) -> String {
    format!(
        "{subject} gives `{key}` in `{field}`, which the ruleset does not declare among its {what} \
         in settlements.json. Use a declared key, or declare it."
    )
}

/// Reports a point work whose kind is undeclared or of a form other than point.
pub(super) fn points(context: &mut Context<'_>, points: &[PointWork], findings: &mut Vec<Finding>) {
    if points.is_empty() {
        return;
    }
    let Some(ruleset) = context.ruleset() else {
        return;
    };
    let subject = subject_capitalised(context);
    let mut misplaced = Vec::new();
    for (i, point) in points.iter().enumerate() {
        let kind = point.kind.as_str();
        let field = format!("points[{i}].kind");
        let (code, message) = match ruleset.mechanisms.settlements.works.get(kind) {
            None => (
                UNKNOWN_RULESET_KEY,
                unknown(&subject, &field, kind, "kinds of work"),
            ),
            Some(work) if !matches!(work.form, WorkForm::Point {}) => (
                KIND_OF_WORK_MISPLACED,
                format!(
                    "{subject} gives `{kind}` in `{field}`, which is {}. Give a kind of work at a point.",
                    form_name(&work.form)
                ),
            ),
            Some(_) => continue,
        };
        let finding = error(context, code, [], message).with("index", count(i));
        if code == UNKNOWN_RULESET_KEY {
            findings.push(finding);
        } else {
            misplaced.push(finding);
        }
    }
    findings.extend(misplaced);
}

/// Reports a structure whose kind is not a declared kind of work that stands on a parcel, and,
/// for one whose kind is, each material it gives that is not declared or that its kind does not
/// allow.
pub(super) fn structure(
    context: &mut Context<'_>,
    row: &StructureRow,
    findings: &mut Vec<Finding>,
) {
    let Some(ruleset) = context.ruleset() else {
        return;
    };
    let subject = subject_capitalised(context);
    let kind = row.kind.as_str();
    let Some(work) = ruleset.mechanisms.settlements.works.get(kind) else {
        let message = unknown(&subject, "kind", kind, "kinds of work");
        findings.push(error(context, UNKNOWN_RULESET_KEY, [], message));
        return;
    };
    if !work.stands_on_parcel() {
        let message = format!(
            "{subject} gives `{kind}` in `kind`, which is {} and does not stand on a parcel. Give \
             a building type or open ground.",
            form_name(&work.form)
        );
        findings.push(error(context, KIND_OF_WORK_MISPLACED, [], message));
        return;
    }
    for (part, given) in [(Part::Roof, &row.roof), (Part::Wall, &row.wall)] {
        let Some(given) = given else {
            continue;
        };
        if let Some(message) = material(ruleset, work, part, given, &subject) {
            let code = if ruleset
                .mechanisms
                .settlements
                .materials
                .get(given.as_str())
                .is_none()
            {
                UNKNOWN_RULESET_KEY
            } else {
                MATERIAL_NOT_ALLOWED
            };
            findings.push(error(context, code, [], message));
        }
    }
}

/// The message for the material `given` of the part `part` of a structure of the kind `work`,
/// if it is not declared or the kind does not allow it.
fn material(
    ruleset: &Ruleset,
    work: &WorkKind,
    part: Part,
    given: &RulesetKey,
    subject: &str,
) -> Option<String> {
    let field = match part {
        Part::Roof => "roof",
        Part::Wall => "wall",
    };
    let key = given.as_str();
    if ruleset.mechanisms.settlements.materials.get(key).is_none() {
        return Some(unknown(subject, field, key, "materials"));
    }
    let Some(building) = work.building() else {
        return Some(format!(
            "{subject} gives `{key}` in `{field}`, but its kind `{}` is open ground, which has no \
             {field}. Remove `{field}`.",
            work.id
        ));
    };
    let allowed = match part {
        Part::Roof => &building.roof.allowed,
        Part::Wall => &building.wall.allowed,
    };
    if allowed.iter().any(|material| material.as_str() == key) {
        return None;
    }
    let list = allowed
        .iter()
        .map(|material| format!("`{material}`"))
        .collect::<Vec<_>>()
        .join(", ");
    Some(format!(
        "{subject} gives `{key}` in `{field}`, which its building type `{}` does not allow: it \
         allows {list}. Give one of them, or remove `{field}` for the type's default.",
        work.id
    ))
}

/// Reports a fortification whose kind is not a declared kind of work of the fortification form.
pub(super) fn fortification(
    context: &mut Context<'_>,
    kind: &RulesetKey,
    findings: &mut Vec<Finding>,
) {
    let Some(ruleset) = context.ruleset() else {
        return;
    };
    let subject = subject_capitalised(context);
    let key = kind.as_str();
    match ruleset.mechanisms.settlements.works.get(key) {
        None => {
            let message = unknown(&subject, "kind", key, "kinds of work");
            findings.push(error(context, UNKNOWN_RULESET_KEY, [], message));
        }
        Some(work) if work.form != (WorkForm::Fortification {}) => {
            let message = format!(
                "{subject} gives `{key}` in `kind`, which is {} rather than a fortification. Give \
                 a kind of work that is a fortification.",
                form_name(&work.form)
            );
            findings.push(error(context, KIND_OF_WORK_MISPLACED, [], message));
        }
        Some(_) => {}
    }
}

/// The kind of work of the structure `h`, read through the context, if the ruleset declares it
/// as a kind that stands on a parcel. A structure whose kind is not has a finding of its own.
fn kind_of<'r>(
    context: &mut Context<'_>,
    ruleset: &'r Ruleset,
    h: Handle<Structure>,
) -> Option<(&'r WorkKind, Id)> {
    let layers = context.layers();
    let (_, structure) = context.get(&layers.physical.structures, h)?;
    let id = layers.physical.structures.id(h)?.clone();
    let work = ruleset
        .mechanisms
        .settlements
        .works
        .get(structure.kind.as_str())?;
    work.stands_on_parcel().then_some((work, id))
}

/// Reports a dwelling whose declared share its structure's kind of work is not divided into.
pub(super) fn dwelling(
    context: &mut Context<'_>,
    ruleset: &Ruleset,
    share: &RulesetKey,
    h: Handle<Structure>,
    findings: &mut Vec<Finding>,
) {
    let Some((work, structure)) = kind_of(context, ruleset, h) else {
        return;
    };
    let shares: &[_] = work.building().map_or(&[], |building| &building.shares);
    if shares
        .iter()
        .any(|listed| listed.as_str() == share.as_str())
    {
        return;
    }
    let message = format!(
        "{} gives `{share}` in `share`, and its structure `{structure}` is of the kind `{}`, which \
         is not divided into dwellings of that share. Give a share the kind lists, or a structure \
         of a kind that lists it.",
        subject_capitalised(context),
        work.id
    );
    findings.push(error(
        context,
        SHARE_NOT_IN_BUILDING_TYPE,
        [structure],
        message,
    ));
}

/// Reports an establishment of a declared kind that its structure's kind of work does not house.
pub(super) fn establishment(
    context: &mut Context<'_>,
    ruleset: &Ruleset,
    kind: &RulesetKey,
    h: Handle<Structure>,
    findings: &mut Vec<Finding>,
) {
    let Some((work, structure)) = kind_of(context, ruleset, h) else {
        return;
    };
    if work
        .establishments()
        .iter()
        .any(|housed| housed.as_str() == kind.as_str())
    {
        return;
    }
    let message = format!(
        "{} is of the kind `{kind}`, and its structure `{structure}` is of the kind `{}`, which \
         does not house it. Put it in a structure of a kind that houses it, or list `{kind}` \
         among the kind's establishments.",
        subject_capitalised(context),
        work.id
    );
    findings.push(error(
        context,
        ESTABLISHMENT_NOT_HOUSED,
        [structure],
        message,
    ));
}
