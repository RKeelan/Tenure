use serde_json::{Value, json};
use tenure_core::finding::Finding;
use tenure_core::validate::topology::DANGLING_REFERENCE;

use super::*;
use crate::fixtures::town_run;
use crate::step::{Observer, System};

/// Keeps each system that ran, with the rows it touched.
#[derive(Default)]
struct Log(Vec<(System, u64)>);

impl Observer for Log {
    fn begin(&mut self, _: System) {}

    fn end(&mut self, system: System, rows: u64) {
        self.0.push((system, rows));
    }
}

/// The days that a test runs.
const DAYS: u32 = 8;

fn command(edits: Value) -> Command {
    serde_json::from_value(json!({ "command": "edit-streets", "edits": edits })).unwrap()
}

/// Adds a street node `id` in open ground, or moves it there.
fn node(edit: &str, id: &str, x: i32) -> Value {
    json!({ "edit": edit, "id": id, "status": "canon", "record": { "at": [x, 1100] } })
}

/// Adds a street segment `id` from the market cross to `to`.
fn lane(id: &str, to: &str) -> Value {
    json!({ "edit": "add-street-segment", "id": id, "status": "canon",
            "record": { "from": "market-cross", "to": to, "kind": "road", "width": 30 } })
}

/// Commands and the days on which they take effect. The third cannot be carried out, since a
/// frontage lies along the street, and nor can the fourth, since the third is refused whole. Each of
/// the two begins with an edit that could be made.
fn commands() -> Vec<(u32, Command)> {
    vec![
        (
            0,
            command(json!([
                node("add-street-node", "mill-end", 1700),
                lane("mill-lane", "mill-end")
            ])),
        ),
        (
            3,
            command(json!([node("change-street-node", "mill-end", 1750)])),
        ),
        (
            3,
            command(json!([
                node("add-street-node", "far-end", 1900),
                { "edit": "remove-street-segment", "id": "high-street-1" }
            ])),
        ),
        (
            3,
            command(json!([
                node("add-street-node", "near-end", 1800),
                lane("far-lane", "far-end")
            ])),
        ),
        (
            6,
            command(json!([{ "edit": "remove-street-segment", "id": "mill-lane" }])),
        ),
    ]
}

/// Gives each command on its day to a run of the town, applies it at once if `paused`, and
/// returns the digest after each day and the outcomes.
fn play(commands: &[(u32, Command)], paused: bool) -> (Vec<u64>, Vec<Outcome>) {
    let mut run = town_run();
    let mut outcomes = Vec::new();
    let digests = (0..DAYS)
        .map(|day| {
            for (_, command) in commands.iter().filter(|&&(on, _)| on == day) {
                run.queue(command.clone()).unwrap();
                if paused {
                    run.apply_queued(&mut outcomes);
                }
            }
            run.step(&mut (), &mut outcomes);
            run.digest().total()
        })
        .collect();
    (digests, outcomes)
}

/// The commands of some outcomes and their days, as a host writes them to a journal and reads them
/// back.
fn journal<'a>(outcomes: impl IntoIterator<Item = &'a Outcome>) -> Vec<(u32, Command)> {
    outcomes
        .into_iter()
        .map(|outcome| {
            let line = serde_json::to_string(outcome).unwrap();
            let line: Value = serde_json::from_str(&line).unwrap();
            assert_eq!(line.get("refusal").is_some(), outcome.refusal.is_some());
            let day = u32::try_from(line["day"].as_u64().unwrap()).unwrap();
            let command = serde_json::from_value(line["command"].clone()).unwrap();
            (day, command)
        })
        .collect()
}

/// The findings a command was refused for.
fn findings(outcome: &Outcome) -> &[Finding] {
    match &outcome.refusal {
        Some(Refusal::Invalid { findings }) => findings,
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_command_has_the_same_effect_whether_it_is_queued_or_given_while_paused() {
    let (paused, paused_outcomes) = play(&commands(), true);
    let (queued, queued_outcomes) = play(&commands(), false);
    assert_eq!(paused, queued);
    assert_eq!(paused_outcomes, queued_outcomes);
}

#[test]
fn only_the_commands_carried_out_change_a_run() {
    let (digests, outcomes) = play(&commands(), false);
    for (day, digest) in (0..).zip(digests) {
        let earlier: Vec<_> = commands().into_iter().filter(|&(on, _)| on < day).collect();
        let without = play(&earlier, false).0[day as usize];
        let carried_out = outcomes
            .iter()
            .any(|outcome| outcome.day == day && outcome.refusal.is_none());
        assert_eq!(digest != without, carried_out, "on day {day}");
    }
}

#[test]
fn each_command_has_one_outcome_with_its_ticket_and_its_day() {
    let (_, outcomes) = play(&commands(), false);
    let given = commands();
    assert_eq!(outcomes.len(), given.len());
    for (number, (outcome, (day, command))) in (0..).zip(outcomes.iter().zip(&given)) {
        assert_eq!(outcome.ticket, Ticket(number));
        assert_eq!(outcome.day, *day);
        assert_eq!(outcome.command, *command);
    }
    let refused: Vec<bool> = outcomes.iter().map(|o| o.refusal.is_some()).collect();
    assert_eq!(refused, [false, false, true, true, false]);
    assert_eq!(findings(&outcomes[2])[0].code, DANGLING_REFERENCE);
    assert!(matches!(
        outcomes[3].refusal,
        Some(Refusal::NotFound { edit: 1, .. })
    ));
}

#[test]
fn a_refused_command_changes_nothing() {
    let mut run = town_run();
    let before = run.digest();
    let mut outcomes = Vec::new();
    run.queue(commands().remove(2).1).unwrap();
    run.apply_queued(&mut outcomes);
    assert_eq!(run.digest(), before);
    assert!(!findings(&outcomes[0]).is_empty());
    assert!(
        run.place()
            .physical
            .streets
            .nodes
            .handle("far-end")
            .is_none()
    );
}

#[test]
fn replaying_the_journal_gives_the_same_digest_every_day() {
    let (digests, outcomes) = play(&commands(), false);
    let all = journal(&outcomes);
    assert_eq!(play(&all, true), (digests.clone(), outcomes.clone()));
    // Without the refused commands, too.
    let carried_out = journal(outcomes.iter().filter(|outcome| outcome.refusal.is_none()));
    assert_eq!(carried_out.len(), 3);
    assert_eq!(play(&carried_out, true).0, digests);
}

#[test]
fn a_day_with_more_commands_than_the_queue_holds_can_be_replayed() {
    let mut given = vec![(2, command(json!([]))); MAX_QUEUED];
    let without_last = play(&given, true).0;
    given.push((2, command(json!([lane("mill-lane", "back-lane-w")]))));
    let (digests, outcomes) = play(&given, true);
    assert_eq!(outcomes.len(), MAX_QUEUED + 1);
    assert_ne!(digests[2], without_last[2]);
    assert_eq!(play(&journal(&outcomes), true), (digests, outcomes));
}

#[test]
fn the_digest_covers_every_field_of_a_street() {
    let after = |edit: Value| {
        let mut run = town_run();
        run.queue(command(json!([edit]))).unwrap();
        let mut outcomes = Vec::new();
        run.apply_queued(&mut outcomes);
        assert_eq!(outcomes[0].refusal, None);
        run.digest()
    };
    let changed = |edit: Value| -> Vec<&'static str> {
        let (before, after) = (town_run().digest(), after(edit));
        let before: Vec<_> = before.columns().collect();
        after
            .columns()
            .filter(|column| !before.contains(column))
            .map(|(name, _)| name)
            .collect()
    };
    let node = |key: &str, value: Value| {
        let mut edit = json!({ "edit": "change-street-node", "id": "high-street-n",
            "status": "canon", "record": { "gate": "north-gate", "at": [1000, 1800] } });
        edit[key] = value;
        edit
    };
    let external = json!("survey/streets.pdf");
    assert_eq!(
        changed(node("status", json!("placeholder"))),
        ["street-nodes.status"]
    );
    assert_eq!(
        changed(node("external", external.clone())),
        ["street-nodes.external"]
    );
    let moved = json!({ "gate": "north-gate", "at": [1001, 1800] });
    assert_eq!(changed(node("record", moved)), ["street-nodes.at"]);
    let gated = json!({ "edit": "change-street-node", "id": "back-lane-w", "status": "canon",
        "record": { "gate": "north-gate", "at": [400, 1100] } });
    assert_eq!(changed(gated), ["street-nodes.gate"]);

    let segment = |key: &str, value: Value| {
        let mut edit = json!({ "edit": "change-street-segment", "id": "high-street-2",
            "status": "canon", "record": { "from": "market-cross", "to": "high-street-n",
            "kind": "road", "rank": "main", "width": 80 } });
        if edit.get(key).is_some() || key == "external" {
            edit[key] = value;
        } else {
            edit["record"][key] = value;
        }
        edit
    };
    let cases = [
        ("status", json!("placeholder"), "street-segments.status"),
        ("external", external, "street-segments.external"),
        ("kind", json!("footpath"), "street-segments.kind"),
        ("rank", json!("lane"), "street-segments.rank"),
        ("works", json!(["paving"]), "street-segments.works"),
        ("width", json!(70), "street-segments.width"),
        ("via", json!([[1010, 1500]]), "street-segments.via"),
    ];
    for (key, value, column) in cases {
        assert_eq!(changed(segment(key, value)), [column]);
    }
    let mut turned = segment("from", json!("high-street-n"));
    turned["record"]["to"] = json!("market-cross");
    assert_eq!(
        changed(turned),
        ["street-segments.from", "street-segments.to"]
    );
}

#[test]
#[should_panic(expected = "queued commands must be applied")]
fn a_digest_with_commands_queued_is_a_fault() {
    let mut run = town_run();
    run.queue(command(json!([]))).unwrap();
    let _ = run.digest();
}

/// Applies a command that is carried out.
fn carry_out(run: &mut Run, edits: Value) {
    let mut outcomes = Vec::new();
    run.queue(command(edits)).unwrap();
    run.apply_queued(&mut outcomes);
    assert_eq!(outcomes[0].refusal, None);
}

#[test]
fn the_digest_does_not_depend_on_where_the_streets_are_stored() {
    let add = |id: &str, x: i32| node("add-street-node", id, x);
    let (mut run, mut other) = (town_run(), town_run());
    carry_out(
        &mut run,
        json!([add("mill-end", 1700), add("far-end", 1900)]),
    );
    carry_out(
        &mut other,
        json!([add("far-end", 1900), add("mill-end", 1700)]),
    );
    let end = |run: &Run| run.place().physical.streets.nodes.handle("mill-end");
    assert_ne!(end(&run), end(&other));
    assert_eq!(run.digest(), other.digest());

    let mill = |run: &Run| run.place().physical.streets.segments.handle("mill-lane");
    carry_out(&mut run, json!([lane("mill-lane", "mill-end")]));
    let (first, digest) = (mill(&run), run.digest());
    carry_out(
        &mut run,
        json!([{ "edit": "remove-street-segment", "id": "mill-lane" }]),
    );
    assert_ne!(run.digest(), digest);
    carry_out(&mut run, json!([lane("mill-lane", "mill-end")]));
    assert_ne!(mill(&run), first);
    assert_eq!(run.digest(), digest);
}

#[test]
fn the_order_of_the_works_of_a_street_does_not_change_the_digest() {
    let digest = |works: Value| {
        let mut lane = lane("mill-lane", "back-lane-w");
        lane["record"]["works"] = works;
        let mut run = town_run();
        carry_out(&mut run, json!([lane]));
        run.digest()
    };
    let paved = digest(json!(["paving", "bridge"]));
    assert_eq!(paved, digest(json!(["bridge", "paving"])));
    assert_ne!(paved, digest(json!(["bridge"])));
}

#[test]
fn the_rows_of_the_commands_are_the_edits_given() {
    let mut run = town_run();
    let mut given = commands();
    // Two edits that are carried out, and two that are refused.
    run.queue(given.remove(0).1).unwrap();
    run.queue(given.remove(1).1).unwrap();
    let (mut log, mut outcomes) = (Log::default(), Vec::new());
    run.step(&mut log, &mut outcomes);
    let refused: Vec<bool> = outcomes.iter().map(|o| o.refusal.is_some()).collect();
    assert_eq!(refused, [false, true]);
    // Travel counts the three streets of the town and the one that was added. It gives out the
    // facilities, to nobody, so none is left for the weekly work, and there is no establishment.
    let rows = [
        (System::Commands, 4),
        (System::Travel, 4),
        (System::Monthly, 0),
        (System::Weekly, 0),
        (System::Production, 0),
        (System::Payments, 0),
    ];
    assert_eq!(log.0, rows);
}

#[test]
fn a_full_queue_gives_the_command_back() {
    let mut run = town_run();
    for number in 0..MAX_QUEUED as u64 {
        assert_eq!(run.queue(command(json!([]))), Ok(Ticket(number)));
    }
    let late = command(json!([lane("mill-lane", "back-lane-w")]));
    let full = run.queue(late.clone()).unwrap_err();
    assert_eq!(
        full.to_string(),
        "the queue is full: 256 commands are waiting"
    );
    assert_eq!(full.0, late);
    run.apply_queued(&mut ());
    assert_eq!(run.queue(late), Ok(Ticket(MAX_QUEUED as u64)));
}
