//! What a person of the document is to the head of their household.

use crate::layers::Layers;
use crate::layers::actors::{Person, PersonRow, Relation};
use crate::ruleset::Ruleset;
use crate::table::Handle;

/// What `person` is to the head of their household, or `None` if they are its head or are not in
/// the place.
///
/// Where the document does not say, a member of an institutional household is a dependant, and so
/// is a person with a bondable status unless the head of their household has one too. Anyone else
/// is kin.
#[must_use]
pub fn relation_to_head(
    layers: &Layers,
    ruleset: &Ruleset,
    person: Handle<Person>,
) -> Option<Relation> {
    let persons = &layers.actors.persons;
    let (_, row) = persons.get(person)?;
    if row.head {
        return None;
    }
    if row.relation.is_some() {
        return row.relation;
    }
    let household = layers.actors.households.get(row.household);
    let institutional = household.is_some_and(|(_, household)| household.kind.is_some());
    let statuses = &ruleset.mechanisms.society.statuses;
    let bondable = |row: &PersonRow| {
        row.statuses.iter().any(|given| {
            let status = statuses.get(given.status.as_str());
            status.is_some_and(|status| status.bondable)
        })
    };
    let has_bound_head = || {
        let mut others = persons.iter().filter_map(|other| persons.get(other));
        others.any(|(_, other)| other.head && other.household == row.household && bondable(&other))
    };
    Some(if institutional || (bondable(&row) && !has_bound_head()) {
        Relation::Dependant
    } else {
        Relation::Kin
    })
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;
    use crate::document::{Id, ParsedDocument};
    use crate::layers::LAYERS;
    use crate::layers::actors::PersonStatus;

    #[test]
    fn a_relation_the_document_does_not_give_follows_from_the_household_and_status() {
        let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
        let ruleset = Ruleset::read_dir(&fixtures.join("ruleset")).unwrap();
        let mut document = ParsedDocument::read_dir(&fixtures.join("city"), &LAYERS).unwrap();
        let mut layers = Layers::load(&mut document).unwrap();
        let of = |layers: &Layers, person: &str| {
            let person = layers.actors.persons.handle(person).unwrap();
            relation_to_head(layers, &ruleset, person)
        };
        assert_eq!(of(&layers, "alice-mercer"), None);
        assert_eq!(of(&layers, "garrison-captain"), Some(Relation::Dependant));
        assert_eq!(of(&layers, "tom-mercer"), Some(Relation::Kin));

        // What Tom is to Alice, once `person` has changed.
        let mut change = |person: &str, head, status: &str, relation| {
            let person = layers.actors.persons.handle(person).unwrap();
            let (frame, mut row) = layers.actors.persons.get(person).unwrap();
            row.head = head;
            row.statuses = vec![PersonStatus {
                dimension: Id::new("freedom").unwrap(),
                status: Id::new(status).unwrap(),
            }];
            row.relation = relation;
            layers.actors.persons.set(person, (frame, row));
            of(&layers, "tom-mercer")
        };
        // A slave of a free head is a dependant, unless the document says otherwise.
        let (kin, dependant) = (Some(Relation::Kin), Some(Relation::Dependant));
        let child = Some(Relation::Child);
        assert_eq!(change("tom-mercer", false, "free", None), kin);
        assert_eq!(change("tom-mercer", false, "slave", child), child);
        assert_eq!(change("tom-mercer", false, "slave", None), dependant);

        // A slave is kin of a head who is a slave too, but a dependant where there is no head.
        assert_eq!(change("alice-mercer", true, "slave", None), kin);
        assert_eq!(change("alice-mercer", false, "slave", None), dependant);
    }
}
