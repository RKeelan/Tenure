//! Lists of rows that building rules share by name.

use crate::catalogue::{Buildings, Candidate, Catalogue, Grade, GradedRule, NamedRow, Row, Rule};
use crate::failure::Failure;

/// A catalogue's rules, with each name of a row list replaced by the library's rows. Fails if the
/// library lacks any of the names.
pub fn resolve_rows(catalogue: &Catalogue) -> Result<Buildings<Row>, Failure> {
    let mut unknown = Vec::new();
    let mut expand = |rule: &Rule, path: String| {
        let mut rows = Vec::new();
        for (i, row) in rule.rows.iter().enumerate() {
            match row {
                NamedRow::Row(row) => rows.push(Row::clone(row)),
                NamedRow::List(name) => match catalogue.library.rows.get(name) {
                    Some(list) => rows.extend(list.iter().cloned()),
                    None => unknown.push(format!("\"{name}\" at {path}/rows/{i}")),
                },
            }
        }
        with_rows(rule, rows)
    };
    let resolved = catalogue.buildings.map(|kind, rules| {
        let mut out = Vec::new();
        for (i, rule) in rules.iter().enumerate() {
            let path = format!("/{kind}/{i}");
            out.push(match rule {
                Candidate::Plain(rule) => Candidate::Plain(Box::new(expand(rule, path))),
                Candidate::Graded(rule) => {
                    let grades = rule.grades.iter().enumerate().map(|(j, grade)| Grade {
                        weight: grade.weight,
                        plan: expand(&grade.plan, format!("{path}/grades/{j}/plan")),
                    });
                    Candidate::Graded(Box::new(GradedRule {
                        when: rule.when.clone(),
                        grades: grades.collect(),
                        weights: rule.weights.clone(),
                    }))
                }
            });
        }
        out
    });
    if unknown.is_empty() {
        Ok(resolved)
    } else {
        let unknown = unknown.join(", ");
        Err(Failure::Faulty(format!("Unknown row lists: {unknown}")))
    }
}

fn with_rows(rule: &Rule, rows: Vec<Row>) -> Rule<Row> {
    let rule = rule.clone();
    Rule {
        when: rule.when,
        layout: rule.layout,
        ranges: rule.ranges,
        storeys: rule.storeys,
        bays: rule.bays,
        roof: rule.roof,
        rows,
        placements: rule.placements,
        fittings: rule.fittings,
        finishes: rule.finishes,
        states: rule.states,
        reductions: rule.reductions,
        limits: rule.limits,
    }
}
