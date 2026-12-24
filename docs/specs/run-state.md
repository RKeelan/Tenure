# The run state

The run state is what a simulated run changes from day to day: the people, their households, and what they hold ([Design](../Design.md), "The run state"). It is laid over the city document, which a run never changes. This document specifies how its rows are stored and identified. The code is in `crates/tenure-sim/src/`.

## Tables

Most kinds of row are held in the tables of `tenure_core::table`, whose rules are the design's ([Design](../Design.md), "How rows are stored"). A row has a slot of its own and a handle, and an index finds it by its identifier.

Rows that belong to another row, and are read with it, are held in groups instead, in `groups.rs`. The people of a household are such a group.

- The rows of a group lie side by side, so a pass over the owners reads their rows in order. A table with a slot for each row would spread them wherever a slot was free.
- The owner's row says where its group is.
- A row of a group has no handle, since it moves when its group grows or shrinks. It is addressed by its group and its position in the group. When a row is removed, the group's last row takes its position.
- A group of some number of rows has room for the next power of two at or above it. Room that a group gives up is used again by the next group that needs as much, the lowest first. The memory used is therefore bounded by the most groups there have been at once of each size, added over the sizes, and does not follow the length of the run.

Nothing in a result depends on the slot of a row or on its position in a group.

## Identifiers

Everything created during a run has a 64-bit identifier, which is stored and never used again. An identifier is made of two numbers:

- the number of its kind, in bits 48 to 52;
- a count within the kind, from 1, in the 48 bits below.

The kinds are:

- 1, a household;
- 2, a person.

A kind's number is from 1 to 31, and is never changed or given to another kind. Each kind counts on its own, and how many identifiers it has given is part of the run state. Every identifier is below 2⁵³, so a JavaScript number holds it exactly. Consecutive identifiers fall on consecutive days when work is spread over 7 or 28 days by the remainder of the identifier.
