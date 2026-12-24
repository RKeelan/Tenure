# The run state

The run state is what a simulated run changes from day to day: the people, their households, and what they hold ([Design](../Design.md), "The run state"). It is laid over the city document, which a run never changes. This document specifies its tables, its identifiers, how money and goods enter it, and how two run states are compared. The code is in `crates/tenure-sim/src/`.

The run state refers to the ruleset by position: a household's class is the class's position in the ruleset's list of classes, from 0. A saved run holds the part of its ruleset that the simulation uses, so a position keeps its meaning for as long as the run keeps its ruleset. The command that continues a saved run under a changed ruleset translates every position, through the text identifiers of what the two rulesets declare.

## Tables

Most kinds of row are held in the tables of `tenure_core::table`, whose rules are the design's ([Design](../Design.md), "How rows are stored"). A row has a slot of its own and a handle, and an index finds it by its identifier. Households are such a table.

Rows that belong to another row, and are read with it, are held in groups instead, in `groups.rs`. The people of a household are such a group.

- The rows of a group lie side by side, so a pass over the owners reads their rows in order. A table with a slot for each row would spread them wherever a slot was free.
- The owner's row says where its group is.
- A row of a group has no handle, since it moves when its group grows or shrinks. It is addressed by its group and its position in the group. When a row is removed, the group's last row takes its position.
- A group of some number of rows has room for the next power of two at or above it. Room that a group gives up is used again by the next group that needs as much, the lowest first. The memory used is therefore bounded by the most groups there have been at once of each size, added over the sizes, and does not follow the length of the run.

Nothing in a result depends on the slot of a row or on its position in a group, except that the first person of a household is its head.

## Identifiers

Everything created during a run has a 64-bit identifier, which is stored and never used again. An identifier is made of two numbers:

- the number of its kind, in bits 48 to 52;
- a count within the kind, from 1, in the 48 bits below.

The kinds are:

- 1, a household;
- 2, a person;
- 3, a dwelling.

A kind's number is from 1 to 31, and is never changed or given to another kind. Each kind counts on its own, and how many identifiers it has given is part of the run state. Every identifier is below 2⁵³, so a JavaScript number holds it exactly. Consecutive identifiers fall on consecutive days when work is spread over 7 or 28 days by the remainder of the identifier.

## Households

A household has:

- its identifier;
- its standing, which is either its class with its grade, if it has one ([classes](ruleset.md#classes)), or, for an institutional household, its kind ([kinds of institutional household](ruleset.md#kinds-of-institutional-household));
- its people, as a group;
- its home, if it has one.

A household may have no people, as when it is new or its last member has died. It ends only when it is removed, which leaves its home empty, and one that still has people cannot be removed.

## People

A person has:

- their identifier;
- the day of birth, counted from the first day of the run, and so negative for a person older than the run;
- their sex;
- their relation to the head of the household: the head, the head's spouse, child or other kin, or a dependant who is not kin, such as a servant, a slave or a member of a garrison;
- their status in each of the ruleset's [dimensions](ruleset.md#dimensions), as the status's position among those of the dimension.

These take 20 bytes a person. A position in the ruleset is held in one byte, so a run takes a ruleset with at most 256 each of classes, grades in a class, kinds of institutional household and statuses in a dimension.

A person is addressed by their household and their position in it, which change as the household does. Whatever refers to a person across days, such as a scheduled event, stores the person's identifier, and an index gives the household and position.

The first person of a household is its head, and nobody else in it is. Every change keeps this so:

- The first person to join a household joins as its head, and the rest as something else.
- A head leaves a household only as the last person in it. If others remain, one of them is made the head first, and the former head becomes something else to the new one. Which of them it is, and what the others then are to the new head, is for the rule that makes the change to say. The others keep the relations they had until that rule changes them, so that a widow whose child becomes the head does not stay a spouse.
- A person who moves to another household keeps their identifier, day of birth, sex and statuses, and has a new relation.
- A household splits when some of its people move to a new household. The household they leave keeps its identifier.

A change that would break one of these rules is refused, and leaves everything as it was.

## Dwellings

A dwelling has:

- its identifier;
- the [dwelling of the city document](upper-layers.md#dwellings-1) that it is, which gives its building, its share of the building and its floor area;
- the household whose home it is, or none if it is empty.

A dwelling is home to one household at most, and a household has one home at most, however many dwellings it holds. The two always agree: a household that moves leaves its old home empty, and cannot take a home that another household has.

## Money and goods at the start

Money and goods are conserved over all accounts ([Design](../Design.md), "The economy"), and a run's opening balances are no exception. The money that households, establishments and funds hold when a run starts is entered against the issue account, and the goods they hold against the production account. Each of these two accounts therefore starts below nothing by what the others hold, and the sum over all accounts, of money and of each good, starts at nothing and stays there.

Where the ruleset has a [money good](mechanisms.md#m5-money-good), the issue account also starts with a stock of that good, worth at par all the money in existence. That stock is entered against the production account, as the goods that others hold are.

## The digest

The digest of a run state is a 64-bit number that stands for all of it. Two states with the same digest are taken to be the same. Tests compare digests to show that a run gives the same result on every platform, and that saving and loading a run changes nothing.

- Each value is hashed with the name of its column and the identifier of its row, and the digest is the sum of the hashes, modulo 2⁶⁴. It does not depend on where rows are stored.
- A reference to another row is written as the row's identifier, never as a handle.
- Each column has a default value, which is written as zero, and zero adds nothing.
- Each column also has a digest of its own, which shows where two states differ.
- How many identifiers each kind has given is part of the digest, since two states that differ in it do not go on alike.

## Adding a column or a table

A new column or table must leave existing identifiers, digests and saved runs as they were:

- A new kind of row takes the next free number ([Identifiers](#identifiers)).
- A new column has a default that means what its absence meant, and is written to the digest as zero. A saved run without the column loads with the default in every row, and has the digest it had before.
- A new table is empty in a saved run that lacks it, and an empty table adds nothing to the digest. The rows it gains when a run is populated add to the digest of that run, and leave the digest of every other column as it was.
- The name of a column in the digest is its table's and its own, as in `people.born`. It is never changed or used for another column. A column whose meaning changes takes a new name.
- A value that a column could not hold before must not be written as a word that already stands for another value.
- A change to the digest that a test has on record is therefore expected only when the state itself has changed. The digests of the columns show which part of it.
