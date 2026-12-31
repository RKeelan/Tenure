//! Lists of rows that building rules share by name.

use crate::catalogue::{
    Buildings, Candidate, Catalogue, Grade, GradedRule, NamedRow, Row, Rule, plans,
};
use crate::failure::Failure;

/// The most rows that a catalogue's rules can have once each name of a list is replaced. A real
/// package has a few thousand, and a faulty one could name a long list many times.
const MOST_ROWS: usize = 100_000;

impl Catalogue {
    /// The catalogue with each name of a row list replaced by the library's rows, as
    /// [`generate_building`](crate::building::generate_building) needs it. Fails if the library
    /// lacks any of the names, or if the rules would have more than 100,000 rows.
    pub fn resolve(self) -> Result<Catalogue<Row>, Failure> {
        Ok(Catalogue {
            buildings: resolve_rows(&self)?,
            library: self.library,
            parts: self.parts,
            materials: self.materials,
            fallback: self.fallback,
            limits: self.limits,
        })
    }
}

/// A catalogue's rules, with each name of a row list replaced by the library's rows. Fails if the
/// library lacks any of the names, or if there are too many rows.
pub fn resolve_rows(catalogue: &Catalogue) -> Result<Buildings<Row>, Failure> {
    let lists = &catalogue.library.rows;
    let plans = plans(&catalogue.buildings);
    let rows = plans.iter().flat_map(|plan| &plan.plan.rows);
    let total = rows.fold(0_usize, |total, row| {
        total.saturating_add(match row {
            NamedRow::Row(_) => 1,
            NamedRow::List(name) => lists.get(name).map_or(0, Vec::len),
        })
    });
    if total > MOST_ROWS {
        return Err(Failure::Faulty("Too many rows".to_owned()));
    }
    let mut unknown = Vec::new();
    let mut expand = |rule: &Rule, path: String| {
        let mut rows = Vec::new();
        for (i, row) in rule.rows.iter().enumerate() {
            match row {
                NamedRow::Row(row) => rows.push(Row::clone(row)),
                NamedRow::List(name) => match lists.get(name) {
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

#[cfg(test)]
mod tests {
    use serde_json::json;
    #[cfg(target_arch = "wasm32")]
    use wasm_bindgen_test::wasm_bindgen_test as test;

    use super::*;

    /// A catalogue with a list of 1,000 rows, which its two rules name
    fn catalogue(times: [usize; 2]) -> Catalogue {
        let row = json!({
            "edge": "open", "storey": 1, "spacing": 2, "pier": 0.3, "sill": 1, "head": 2,
            "shape": "flat", "part": "window",
        });
        let rule = |times| {
            json!({
                "layout": "single",
                "storeys": [],
                "roof": { "family": "flat", "surface": "tile" },
                "rows": vec!["windows"; times],
            })
        };
        let [plain, graded] = times.map(rule);
        let catalogue = json!({
            "buildings": { "house": [plain], "barn": [{ "grades": [{ "weight": 1, "plan": graded }] }] },
            "library": { "rows": { "windows": vec![row; 1000] } },
            "parts": {},
            "materials": { "roof": {}, "wall": {}, "surfaces": {} },
            "fallback": { "roof": "tile", "wall": "stone", "ground": "earth" },
            "limits": { "near": 1, "middle": 1, "materials": 1 },
        });
        serde_json::from_value(catalogue).unwrap()
    }

    #[test]
    fn a_catalogue_with_too_many_rows_is_refused() {
        let resolved = catalogue([1, 99]).resolve().unwrap();
        let rows: usize = plans(&resolved.buildings)
            .iter()
            .map(|p| p.plan.rows.len())
            .sum();
        assert_eq!(rows, MOST_ROWS);
        let refused = Err(Failure::Faulty("Too many rows".to_owned()));
        assert_eq!(catalogue([1, 100]).resolve(), refused);
        assert_eq!(catalogue([100_000, 100_000]).resolve(), refused);
    }
}
