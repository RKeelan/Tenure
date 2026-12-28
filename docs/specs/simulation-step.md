# The simulation step

The simulation advances a run one day at a time ([Design](../Design.md), "The day is the step"). This document specifies the parts of a step that every system shares: the count of days, the order of the systems, what the host can measure, how events are filed under the days to come, and how weekly and monthly work is spread. The code is in `step.rs`, `events.rs` and `span.rs` in `crates/tenure-sim/src/`. What a run holds is specified in [The run state](run-state.md).

## Days

The days of a run are counted from 0. Day 0 is the first day that is simulated: a run is populated as it stands at the dawn of day 0, and the first step runs day 0. Days before the run, such as those on which its first people were born, are negative. The last day a run can have is 2³¹ − 1, which is the last that a day of birth can hold.

The run holds the next day, which is the first that has not begun. The state changes only within a step, so between steps every day before the next day is complete. The one exception is that the host may apply the queued [commands](commands.md#when-a-command-takes-effect) between steps, as it does while the clock is paused and before it saves the run.

The run holds the date of day 0, which is [the day after the main grain harvest](run-state.md#the-first-day), as a number of days from 1 January 1970 in the modern calendar, negative before it. The date of any other day is as many days from it, so the leap years of the ruleset's [calendar](ruleset.md#the-calendar) are kept. It is not in the digest, since it follows from the ruleset and the year in which the run starts.

## The order of the systems

The systems run in this order:

- commands: those that are queued are applied;
- travel: the [travel tables](travel.md#rebuilds) are made again and the [facilities](travel.md#giving-out-the-facilities) given out by them, if the streets have changed;
- calendar: what is due is raised, such as a season, a harvest or a levy;
- monthly work, of the rows whose day it is;
- weekly work: the [kinds of facility](travel.md#giving-out-the-facilities) that have limits and whose day it is are given out, and then comes the work of the rows whose day it is;
- hazards;
- production;
- carriage;
- buying, and the adjustment of prices;
- consumption;
- health events;
- payments: levies, wages, rents, loans and upkeep that fall due;
- totals and metrics.

The commands are applied before the day begins, as they are when the host applies them between steps. Then the day begins, and its events are put in order. That work is no system's, so its time is not charged to any.

Travel comes next, so that every other system reads the tables of the day's streets. It has work on the first day, on the day after a run is loaded unless the host has [given it the tables](travel.md#snapshots), and on a day whose streets differ from those of the day before.

Monthly and weekly work come after the calendar, so that they see what the day has raised, and before hazards and production, because weekly work allots the hours that a fire takes from and that establishments produce with. Monthly work comes first because it changes who is in a household, and so the hours that weekly work allots.

Work that is done for a whole settlement on one day, such as [moving house](mechanisms.md#m62-movement-of-persons-and-households), is done on the first of every 28 days, counted from day 0. It comes after the work of the households of that day.

A system has a place in the order whether or not it has any work yet. One without work is not run, and the host is not told of it. Travel is run, and the host told of it, only on the days when tables are made. The host is told of the commands every day, whether or not any are queued.

## What the host measures

The simulation cannot read a clock. The host passes each step an observer, which is called as each system begins, and as it ends with the number of rows it touched. The host reads its own clock in those calls. The observer is given nothing of the run, so it cannot change what happens. An observer that does nothing costs nothing.

The rows a system touches are those it reads or writes, and the events it takes. To find the rows that are due, a pass reads the identifier of every row of the table, and counts them all. A row that one pass visits is counted once for that pass. For the commands, the rows are the edits given, those of refused commands included. For travel, they are the segments of the city, and the households as well if the facilities are given out. For the weekly work they are the households, on the days when a kind of facility with limits is given out in it. The count is the same on every machine, and is not part of the run state. It differs between a run and the same run loaded on the first day after loading, when the loaded one makes its tables.

## Events

What will happen on a day that is already known, such as the end of an illness, is filed under that day. An event has:

- its day;
- its kind, which has a number from 1 to 2047 and says what kind of row it happens to;
- the identifier of its subject, which is a row of that kind.

Anything else there is to know is on the subject's row. An event takes 8 bytes, besides the spare capacity of its day's list.

The events of a day are put in order when the day begins, by the number of their kind and then by the identifier of their subject. The order in which they were filed has no effect. An event that is filed twice under a day, as when it is put off and then brought back, happens once. Each kind belongs to one system, which takes all the day's events of that kind in its turn. Where events compete for something, that system settles their order as it does for any other claims ([Design](../Design.md), "Determinism").

An event can be filed only under a day that has not begun, because the system that would take it may already have had its turn. What is due on the day in progress is done at once. An event that no system has taken when its day ends is a fault in the simulation. Both stop the program.

A kind's number is part of saved runs, and is never changed or given to another kind.

### Events that no longer apply

An event is never withdrawn. A system takes every event of its kinds, and then checks the subject's row to see whether there is anything to do:

- The subject may be gone. Identifiers are never used again, so the event cannot reach another subject, and the system passes over it.
- The subject may be there and the event no longer apply. Say that a sick person's recovery is filed under day 40, and that on day 35 the illness worsens and a second recovery is filed under day 50. The person's row holds the day on which the illness ends, which is now 50. On day 40 the system takes the first event, reads 50 on the row, and leaves the person sick. A kind of event that can be overtaken in this way needs such a column on its subject's row.

An event that was passed over is still taken, so it is not a fault, and it is counted among the rows touched. Each goes on its own day, so there are at most as many as are filed in a day times the days ahead that they are filed.

An event cannot yet have a subject without an identifier of the run, such as a levy the ruleset declares.

## Weekly and monthly work

Weekly work is spread over 7 days and monthly work over 28, counted from day 0 and independent of the ruleset's calendar. A row does its work on the days whose remainder by 7, or by 28, is that of its identifier. It follows that:

- a row that lives throughout does its weekly work once in any 7 days and its monthly work once in any 28;
- identifiers are given in sequence, so each day has close to an equal share of the rows;
- the day of a household's monthly work is also a day of its weekly work, so its hours are allotted again just after its monthly changes.

Every household whose members change has its hours allotted again on that day, and not only the one being visited. When a person moves, both the household they leave and the one they join are such households.

The households due on a day are visited in the order of their identifiers, never of their slots, since a pass may give identifiers to new rows and slots may differ once a run has been saved and loaded.

A pass works on the people of each household as they were when it began. It gathers the moves between households, and the households that end, and applies them after its last visit, as the design has claims gathered before they are applied ([Design](../Design.md), "Determinism"). So nobody is worked on twice in a day, and no household that is due has ended before its visit.

People do their monthly work with their household. A person who moves to another household may therefore wait less or more than 28 days from one month's work to the next, up to 55 days if they move once.

## The digest

The [digest](run-state.md#the-digest) of a run is taken between days. Besides the rows of its tables it covers:

- the next day, as `run.day`, which is 0 and so adds nothing before the first step;
- each event to come, as `events.day`: its row is the event's kind and subject in one number, with the kind above the lowest 53 bits, and its value is the day plus one;
- [travel](run-state.md#travel): the bounds of the city, whether the tables are current, how the networks are grouped, and the facilities that households use;
- the street graph, which is the part of the city that commands change: each field of a street node or segment is a column, such as `street-segments.width`, and its row is the feature's identifier as a [key](run-state.md#the-digest).

Two runs that are alike today and differ in an event to come therefore have different digests. The digest does not cover the ruleset, the seed, the kind of settlement, the latitude, the ways to the outside markets or the rest of the city. Two runs with the same digest go on alike only if these are the same too.

Queued commands are not covered either, so taking a digest while any are queued stops the program. The host [applies them first](commands.md#saving-and-comparing).
