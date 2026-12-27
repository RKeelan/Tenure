//! Commands, which are how everything outside a run changes it.
//!
//! A command is queued with [`Run::queue`], and [`Run::step`] applies what is queued at the dawn of
//! the day it runs. The host may also apply them between steps, with [`Run::apply_queued`], as it
//! does while the clock is paused. Either way a command takes effect on the next day to run, before
//! anything else happens on it. `docs/specs/commands.md` specifies this.
//!
//! At most [`MAX_QUEUED`] commands can wait.
//!
//! What becomes of each command goes to a [`CommandSink`], from which the host answers whoever
//! gave the command and keeps the journal, since the simulation writes no files.

use std::fmt;

use serde::{Deserialize, Serialize};
use tenure_core::edit::{Refusal, StreetEdit, edit_streets};

use crate::step::{Rows, Run};

/// The most commands that can be queued at once. The whole street graph is checked for each command
/// that edits it, so this bounds how often that is done at one dawn. It does not bound the size of a
/// command, which the host limits.
pub const MAX_QUEUED: usize = 256;

/// Something that a run is told to do from outside.
///
/// In JSON it is an object whose key `command` says which command it is, as `edit-streets`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "command", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Command {
    /// Edits the street graph.
    EditStreets {
        /// The edits, which are accepted or refused as a whole.
        edits: Vec<StreetEdit>,
    },
}

/// The number of a command, by which the host can tell whose command an [`Outcome`] is of. It is
/// unique only within one [`Run`] value: it is not part of the run state, so a run that is loaded
/// counts its commands from 0 again.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct Ticket(u64);

/// The error of queueing a command when [`MAX_QUEUED`] are waiting. It gives the command back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QueueFull(pub Command);

impl fmt::Display for QueueFull {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "the queue is full: {MAX_QUEUED} commands are waiting")
    }
}

impl std::error::Error for QueueFull {}

/// What became of a command.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Outcome {
    /// The ticket given when it was queued.
    pub ticket: Ticket,
    /// The day on which it took effect or was refused, which is the first day it could affect.
    pub day: u32,
    /// The command.
    pub command: Command,
    /// Why it was refused, or `None` if it was carried out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refusal: Option<Refusal>,
}

/// Where a run sends the outcome of each command, in the order in which they were applied.
pub trait CommandSink {
    /// Called just after a command has been carried out or refused.
    fn record(&mut self, outcome: Outcome);
}

/// Discards every outcome.
impl CommandSink for () {
    fn record(&mut self, _: Outcome) {}
}

/// Keeps every outcome.
impl CommandSink for Vec<Outcome> {
    fn record(&mut self, outcome: Outcome) {
        self.push(outcome);
    }
}

/// The commands that have been given and not yet applied.
#[derive(Default)]
pub(crate) struct CommandQueue {
    /// The ticket of the next command.
    next: u64,
    /// The commands, in the order in which they were given.
    waiting: Vec<(Ticket, Command)>,
}

impl CommandQueue {
    /// Whether no command is waiting.
    pub(crate) fn is_empty(&self) -> bool {
        self.waiting.is_empty()
    }
}

impl Run {
    /// Queues a command, which the next step applies at its dawn, or the next call of
    /// [`Run::apply_queued`] if that comes first.
    ///
    /// # Errors
    ///
    /// [`QueueFull`], if [`MAX_QUEUED`] commands are waiting. The command is not queued.
    pub fn queue(&mut self, command: Command) -> Result<Ticket, QueueFull> {
        if self.commands.waiting.len() >= MAX_QUEUED {
            return Err(QueueFull(command));
        }
        let ticket = Ticket(self.commands.next);
        self.commands.next += 1;
        self.commands.waiting.push((ticket, command));
        Ok(ticket)
    }

    /// Applies the queued commands in the order in which they were given, each to the run as those
    /// before it left it, and sends the outcome of each to `sink`.
    ///
    /// A step does this itself. The host calls it between steps: when it pauses the clock, after
    /// each command it queues while the clock is paused, after each command of a journal it replays,
    /// and before it saves the run or takes its digest.
    pub fn apply_queued(&mut self, sink: &mut impl CommandSink) {
        self.apply_commands(sink, &mut Rows::default());
    }

    /// Applies the queued commands, counting the edits in `rows`.
    pub(crate) fn apply_commands(&mut self, sink: &mut impl CommandSink, rows: &mut Rows) {
        let day = self.events.next_day();
        for (ticket, command) in std::mem::take(&mut self.commands.waiting) {
            let refusal = self.apply(&command, rows).err();
            sink.record(Outcome {
                ticket,
                day,
                command,
                refusal,
            });
        }
    }

    /// Carries out a command, or refuses it and changes nothing.
    fn apply(&mut self, command: &Command, rows: &mut Rows) -> Result<(), Refusal> {
        match command {
            Command::EditStreets { edits } => {
                rows.add(edits.len());
                let before = self.place.physical.streets.clone();
                edit_streets(&mut self.place, Some(&self.ruleset), edits)?;
                let after = &self.place.physical.streets;
                self.travel.streets_changed(&before, after, edits);
                Ok(())
            }
        }
    }
}

#[cfg(test)]
mod tests;
