# Commands

Everything outside a run changes it by a command: a player at the client, an agent at the command line, a script or a test. This document specifies the commands, when they take effect, and what the host is told of them. The code is in `crates/tenure-sim/src/command.rs`.

## The commands

In JSON a command is an object whose key `command` is its name. There is one:

- `edit-streets` edits the street graph. Its key `edits` is a list of [edits](edits.md), which are accepted or refused as a whole.

```
{"command":"edit-streets","edits":[{"edit":"remove-street-segment","id":"mill-lane"}]}
```

A run has its own version of the city, made from the city document it was started with. A command changes that version. The run also has the ruleset, against which edits are checked.

## When a command takes effect

A command is queued when it is given. The queue is applied in the order in which the commands were given, and each command is checked against the run as those before it left it. A command that was sound when it was given can therefore be refused when it is applied.

While the clock runs, the queue is applied at the next dawn, as the [first system](simulation-step.md#the-order-of-the-systems) of the step. The host may also apply it between steps, and does so:

- when it pauses the clock, so that no command waits for a dawn that may not come;
- when a command is given while the clock is paused, as soon as it is queued;
- before it saves the run or takes its digest, which can be while the clock runs.

In every case a command takes effect on the next day to run, before anything else happens on that day. So the same commands on the same days have the same results, whenever the queue was applied.

At most 256 commands can be queued. The whole street graph is checked for each command that edits it, so the limit bounds how often that is done at one dawn. A command may have any number of edits, and the host limits its size. When the queue is full, a command is not queued, and the host is given it back and tells whoever gave it.

## Outcomes

A command is either carried out or refused. One that is refused changes nothing. The host is told of each as it is applied, in order, with:

- `ticket`: the number the command was given when it was queued, so that the host can answer whoever gave it. Tickets are not part of the run state. They count from 0 each time a run is started or loaded, so a ticket is unique only until the run is next loaded;
- `day`: the day on which it took effect or was refused;
- `command`: the command;
- `refusal`: why it was refused, as the [edits](edits.md#a-refused-list) specify. The key is left out if the command was carried out.

## Replaying the journal

The simulation writes no files, so the host keeps the journal ([Design](../Design.md), "The run state") from the outcomes it is given.

A segment of the journal follows a state, which is the start of the run or a snapshot. A replay starts from that state and gives the commands of the segment on the days it records and in its order. With the same ruleset, the same seed and the same version of the simulation, it then has the same state on every day.

Saving a snapshot therefore begins a new segment. The day of a command does not show whether a snapshot already contains it, since a command given while the clock is paused may come before or after a snapshot of the same day.

A replay applies the queue after each command, as a paused host does. The commands of one day can be more than the queue holds, since a paused host empties it after each one.

Under the same conditions, a command that was refused is refused again and changes nothing, so refused commands can be replayed or left out.

## Saving and comparing

The queue is not part of the run state. The host therefore applies the queue before it saves the run or takes its [digest](simulation-step.md#the-digest). Taking a digest while commands are queued stops the program.
