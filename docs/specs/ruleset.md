# The ruleset format

A ruleset is a directory, loaded from a path, that supplies the instances and parameters of the simulation's fixed set of mechanisms ([Design](../Design.md), "Rulesets"). The mechanisms themselves are specified in [mechanisms.md](mechanisms.md). This document specifies how a ruleset writes them down: the directory, the manifest and its format number, the form of every number, the conventions every file shares, the JSON Schema, and then each section of the mechanisms in turn. The code is in `crates/tenure-core/src/ruleset/`.

## The directory

A ruleset directory holds one manifest and one file for each section of the mechanisms:

```
<root>/
  ruleset.json
  time.json
```

- `ruleset.json` is the manifest.
- `time.json` holds the section of time and changing rules.

Each section of [mechanisms.md](mechanisms.md) is one file, named for the section, holding a JSON object with one key for each of the section's mechanisms that has parameters. A section's mechanisms are specified below under the section's own heading.

Only the files directly in the directory whose names end in `.json` are read. Any other `.json` file there is an error, so a misspelt file name is caught rather than ignored. Files with other names, such as a README or a list of sources, and subdirectories are left alone.

Every file is required.

## Conventions

Every file is UTF-8 JSON, holding one object. The conventions are those of the city document ([document.md](document.md)) where they apply:

- Keys are `snake_case`. Values chosen from a fixed set, such as the kind of a date expression, are `kebab-case`.
- An object has no keys beyond its schema: an unknown key is an error, as is a key given twice.
- Every number is an integer, written as a [number](#numbers). There are no floating-point numbers.
- An identifier follows the rules of an identifier in the city document: kebab-case, at most 128 bytes, and not a name Windows reserves for a device.
- A text, such as a name, a note or a source, is a string that is not empty.

The instances a ruleset declares of one kind, such as its cycles or its marks, are a list of objects, each with an `id`. An identifier is unique among the instances of its kind, not across the ruleset, since every field that refers to an instance says what kind it refers to. The list keeps the order the ruleset gives, which matters where a mechanism reads it as an order of preference.

The game reads rulesets and does not write them, so there is no canonical form: whitespace and the order of keys are the author's.

## The manifest

`ruleset.json` names the ruleset and gives the format it is written for:

```json
{
  "format": 1,
  "name": "High Medieval France",
  "tileset": "medieval-europe"
}
```

- `format`: the number of the ruleset format the ruleset is written for, a whole number from 1.
- `name`: the ruleset's name, as reports and the client show it.
- `tileset`: the tileset to draw with. It is any text. The game stores it, records it in snapshots and passes it to the client, which finds the tileset by it, but the game does not interpret it.

## Format numbers

The format is the interface between the game's repository and any repository that holds a ruleset. A build of the game reads exactly one format number, and this document specifies that format, number 1.

Loading reads the manifest's `format` before anything else, in the manifest or in any other file, and before it looks at the names of the other files, so that a ruleset written for another number is refused for its number whatever else differs, including which files it has. A missing manifest, or one whose `format` is missing or is not a whole number, is reported first for the same reason. The error for another number says what changed:

- for an earlier number, it lists the change made in each number after the ruleset's, up to the number the build reads;
- for a later number, it says the ruleset needs a newer build, since a build cannot know what a later format changed;
- for 0, it says formats are numbered from 1.

The changes are recorded in the code (`manifest::CHANGES`), one entry for each number from 2, saying in a sentence or two what an author must do to a ruleset written for the number before. A test requires an entry for every number up to the current one. The same changes are listed here.

### Changes

Format 1 is the first. It grows by the sections of the mechanisms as they are added to the format, without a new number, until a ruleset is published against it. Once a ruleset has been published against a format, adding a required file or a required key to it, or changing what an existing one means, needs a new number.

## Numbers

Every number a ruleset gives may carry a note and a source, which reports can cite. A number is either the bare integer or an object with the integer as `value` and an optional `note` and `source`, each a text:

```json
650
{ "value": 650, "note": "a ration of 0.65 kg", "source": "Duby 1968, p. 112" }
```

An object with only `value` means the same as the bare integer. The source is free text; a ruleset that cites the same work often may use any convention it likes, such as an author, year and page.

The integer is in the unit its field states, which follows the conventions of [mechanisms.md](mechanisms.md) and the fixed-point types of `tenure_core::fixed`:

- money is a whole number of the base unit of the money of account (`Money`);
- an amount of a good is in thousandths of its SI unit, or whole items for a good that is counted (`Quantity`);
- shares are in thousandths;
- days, years, months and other counts are whole numbers.

A quantity that the sources give with a fraction is therefore stated in the finer unit, as 0.65 kg is 650. Each field's schema gives its bounds, and a number outside them is an error. A number that is part of a date or the length of a month is still a number, and may carry a note and a source like any other. The format number in the manifest is not: it is a plain integer.

## The JSON Schema

The game publishes a JSON Schema (draft 2020-12) of the format, so that agents can write rulesets against it. It describes the directory as one object with a property for each file, named for the file and holding the file's content; each file's schema is a definition within it. It is generated from the types that read the ruleset, so it cannot drift from them, and:

- `tenure schema` prints it as one line of JSON, and `tenure schema --format text` prints it indented, exactly as it is checked in;
- it is checked in at `schema/ruleset-v1.json`, named for the format number, so that a change to the format shows in review as a change to the file;
- a test fails when the checked-in file differs from the generated schema, and running the tests with `TENURE_UPDATE_FIXTURES=1` rewrites the file.

The schema checks the form of each file. The rules that relate one field to another, such as a mark naming a cycle that exists, are checked when the ruleset is loaded, and are specified with each mechanism below.

## Errors

Every error names the file it is in. Loading reports the first error it finds, in this order:

- a directory or file that cannot be read, or a directory that does not exist;
- a missing manifest, a manifest that is not JSON or not an object, or one whose `format` is missing or is not a whole number;
- a format number other than the one the build reads, saying what changed;
- a `.json` file that is not a file of the format;
- a file that is missing, is not JSON or does not match its schema, the manifest first and then the sections in the order of this document, with serde_json's message, which gives the line and column;
- a field that breaks a rule of its mechanism, section by section;
- a reference from one section to another that does not resolve, or a loop of references across sections.

A field is named by its path from the top of its file: keys joined by `.`, and an item of a list in brackets after the list, by its identifier if it has one and otherwise by its index from 0. So

```
time.json: calendar.marks[michaelmas].date.month: 13 is not a month of the modern calendar, which are numbered 1 to 12
```

### References between sections

Each section's checks resolve the references within it. References from one section to another, such as a harvest anchor in the calendar naming a crop in the section of goods and production, or a mark naming kinds of settlement in the section of settlements, are resolved in a final pass after every section has been read and checked. That pass also refuses loops of references across sections, such as a mark whose date is a crop's harvest when the crop's harvest is dated by that mark. A reference to a section that is not yet part of the format is held as an identifier and is not resolved; the pass grows as the sections it names are added.

## Time and changing rules

`time.json` holds the section of time and changing rules:

- `calendar`: the calendar ([M1](mechanisms.md#m1-calendar)).

### The calendar

The calendar maps the simulation's count of days to the dates in which the ruleset states its rules. Each day has a place in the base solar year, in any number of repeating cycles, and optionally in one lunisolar reckoning. Other mechanisms hold date expressions, which the simulation resolves for the year ahead through the calendar, and marks are date expressions that several mechanisms share.

```json
{
  "calendar": {
    "year": { "kind": "modern" },
    "cycles": [
      {
        "id": "week",
        "length": 7,
        "names": ["sunday", "monday", "tuesday", "wednesday", "thursday", "friday", "saturday"],
        "epoch": { "year": 1970, "month": 1, "day": 4 }
      }
    ],
    "marks": [
      { "id": "michaelmas", "date": { "kind": "date", "reckoning": "julian", "month": 9, "day": 29 }, "tags": ["term-day"] },
      { "id": "ash-wednesday", "date": { "kind": "offset", "from": { "kind": "anchor", "anchor": "easter" }, "days": -46 } }
    ]
  }
}
```

- `year`: the base year.
- `cycles`: optional. The cycles.
- `lunisolar`: optional. The lunisolar reckoning.
- `marks`: optional. The marks.

#### The base year

The base year is one of three kinds, given by `kind`:

- `modern`: the modern calendar, the proleptic Gregorian calendar.
- `declared`: a year of named months laid over the modern calendar, such as the Mexica year of eighteen periods of twenty days and five days that belong to none.
    - `months`: the months in order, each with an `id` and its length in `days`, at least 1, in a year without leap days.
    - `extra_days`: optional. Days at the end of the year that belong to no month, such as the five nemontemi: an `id`, distinct from every month's, and their number in `days`, at least 1. Dates name them by their `id` as they name a month, so a mark can fall on them, but they are not a month: a rule that falls each month does not fall in them.
    - `leap`: optional. The [leap rule](#leap-rules).
    - `first_year` and `first_day`: the year numbered `first_year` begins on `first_day`, a modern or Julian [date](#dates); the years before and after follow by the months, the extra days and the leap rule.
- `world`: the solar year of an invented world, in place of the Earth's.
    - `months`, `extra_days` and `leap`: as for a declared year.
    - `spring_equinox`, `summer_solstice`, `autumn_equinox` and `winter_solstice`: a `month` and `day` of the year on which each falls. The spring equinox is the day of equal day and night after which the days are longer than the nights. Daylight follows the fraction of the year elapsed between them. The four are different days, fall in that order around the year, which may pass the end of the year anywhere, and fall on days that every year has.

A ruleset with a world year has no modern or Julian dates, no Easter, no solar terms and no lunisolar reckoning, all of which are the Earth's, and its dates are in its own year by default.

#### Leap rules

A leap rule lengthens or shortens one month, or the extra days, named by `month`, in the years its `rules` pick. Each rule has:

- `every`: at least 1;
- `offset`: optional, 0 if absent;
- `days`: the days added, or taken away if negative.

A rule picks the years whose number less `offset` is a multiple of `every`, and a year's leap days are the sum of `days` over the rules that pick it. The Gregorian rule is three rules: 1 day every 4 years, −1 every 100 and 1 every 400.

The rules repeat over a period, the least common multiple of their `every`, and the loader finds the fewest and the most days they add by going through one period year by year. To bound that work, the period may be at most 10,000 years; the Gregorian rule's is 400. The rules may not leave the month with fewer than 1 day in any year. A day of the month given without a year, as in a yearly date, may be any day the month has in some year of the period; a day that must fall every year, such as a world year's solstice, must be one the month has in every year.

#### Reckonings

A reckoning is a way of writing dates:

- `modern`: the modern calendar, months numbered 1 to 12;
- `julian`: the Julian calendar, months numbered 1 to 12, built in as a second way of writing a solar date;
- `declared`: the declared or world year, months named by their identifiers;
- `lunisolar`: the lunisolar reckoning, months numbered 1 to 12, with an intercalary month marked as a leap month.

A date that names no reckoning is in the modern calendar, or in the world year in a ruleset that has one. A date may use only a reckoning the calendar has: `declared` needs a declared or world year, `lunisolar` needs a lunisolar reckoning, and `modern` and `julian` need the Earth's year. Years in the modern and Julian calendars are numbered astronomically: the year before 1 is 0, and the year before that −1.

#### Dates

A date is one day, with its year:

- `reckoning`: optional. `modern`, `julian` or `declared`; a date with a year cannot be in the lunisolar reckoning.
- `year`, `month` and `day`. The month is a number or an identifier as its reckoning requires, and the day must exist in that month of that year.

A month or a day of a cycle may be given by its number from 1, as a [number](#numbers), or by its name, as an identifier.

#### Cycles

A cycle is a repeating run of days, such as a week, a market cycle or a sixty-day cycle:

- `id`;
- `length`: its length in days, at least 1;
- `names`: optional. The names of its days, as identifiers, one for each day, in order from its first. Without names its days are given by number;
- `epoch`: a [date](#dates) that is the cycle's first day.

#### The lunisolar reckoning

A ruleset has at most one lunisolar reckoning, with a table of years, a rule for the years beyond it, or both:

- `table`: optional. Consecutive lunisolar years, in order. Each has:
    - `begins`: the modern or Julian [date](#dates) of its first day;
    - `months`: the length of each month, 29 or 30 days: 12 months, or 13 in a year with an intercalary month;
    - `leap`: in a year of 13 months, the position in `months` of the intercalary month, from 2 to 13, which repeats the number of the month before it. A year of 12 months has no `leap`.

  Each year after the first must begin on the day after the year before ends.
- `rule`: optional. The rule for the days the table does not cover, with months by mean lunation in integer arithmetic, and the months numbered and the intercalary month placed by one of:
    - `solar-terms`: the principal solar terms are the twelve at longitudes divisible by 30°. The month that contains the winter solstice is month 11. When 13 months begin between the start of one month 11 and the start of the next, the first of them that contains no principal term is intercalary and repeats the number of the month before it; otherwise there is no intercalary month in that span.
    - `spring-equinox`: month 1 is the first of the year, and the year has months 1 to 12. When month 12 ends, the month that would begin the next year is compared with the spring equinox: if it begins before the equinox, it is instead an intercalary thirteenth month of the outgoing year, repeating month 12, and the next year begins with the month after it.

A lunisolar year is numbered by the year of the base calendar in which it begins.

The table governs every day it covers. Past either end of the table:

- with a rule, the rule's months continue from the table's: the first month after the table begins on the day after the table's last day, and the last month before it ends on the day before its first day. A month at the join runs from that day to the next or previous new moon the rule computes, so no day is left out or counted twice, and the months are numbered by the rule.
- without a rule, the reckoning has no dates. A run whose days reach past the table, or a date of the reckoning that would need to be resolved there, is an error when the run reaches that year.

The rule's arithmetic is not specified in this document. The epoch and length of the mean lunation, the day on which a month whose new moon falls at a given instant begins, and the computation of the solar terms and the equinox are fixed by the simulation, are not parameters of the ruleset, and are specified with the simulation's resolution of the calendar.

#### Anchors

An anchor is a day the simulation computes, from a fixed set:

- `easter`: Easter Sunday by the Julian computus;
- `spring-equinox`, `summer-solstice`, `autumn-equinox` and `winter-solstice`;
- `{"solar-term": n}`: the day of the solar term at the sun's longitude `n` degrees, a multiple of 15 from 0, the spring equinox, to 345, so that 15 is Clear and Bright (Qingming) and 270 the winter solstice;
- `lunisolar-new-year`: the first day of the lunisolar year;
- `{"harvest-start": crop}` and `{"harvest-end": crop}`: the first and last days of the named crop's harvest ([M13](mechanisms.md#m13-recipe)).

Easter and the solar terms need the Earth's year, and the lunisolar new year a lunisolar reckoning.

#### Date expressions

A date expression gives the days on which something falls. It is an object whose `kind` is one of:

- `date`: a month and day every year, in any reckoning: `reckoning` (optional), `month`, `day`, and `leap`, optionally `true` for the intercalary month of that number in the lunisolar reckoning. A day that a month has only in some years, such as 29 February, falls only in those years.
- `anchor`: the day of an anchor: `anchor`.
- `offset`: days before or after another day, optionally moved to a day of a cycle: `from`, the day it counts from; `days`, optional, days after it or before it if negative; and `moved`, optional, with a `cycle`, a `day` of it and a `direction`: `on-or-after`, `on-or-before` or `nearest`, which takes the later of two days equally near. The days are counted first and the move made after. It has `days`, `moved` or both. So Ember Wednesday in September, the Wednesday after Holy Cross, is an offset of 1 day from the mark for Holy Cross, moved to the Wednesday on or after.
- `cycle-day`: every occurrence of a day of a cycle: `cycle` and `day`.
- `lunar-days`: days of every lunisolar month, regular or intercalary: `days`, ascending, each a number from 1 to 30 or, at the end only, `last`, the month's last day, whatever its length. Day 30 falls only in months of 30 days.
- `range`: the days from one day to the next occurrence of another, both included: `from` and `to`.
- `every`: an expression that holds only in some years: `years`, at least 1; `offset`, optional, 0 if absent; and `date`, the expression. It holds in the years of the base year whose number less `offset` is a multiple of `years`.
- `from-start`: `days` counted from the start of the obligation that holds the expression. Only an obligation's own dates may use it, so a mark may not.
- `mark`: the days of the mark named by `mark`.
- `slot`: a slot that each settlement fills with a date expression of its own, such as its market day, with an optional `default` for a settlement that does not fill it. Only a mark's whole expression may be a slot, and the mark is the slot's name. The default may be any expression a mark may have but another slot.

A single day is a `date`, an `anchor`, an `offset`, or a `mark` whose expression is one of these. An offset counts from a single day, and the ends of a range are single days.

The `mark` kind is how a rule refers to a date shared by many, such as a quarter day on which rents and wages fall: the date is declared once as a mark and each rule names it.

#### Marks

A mark is a named date expression that several mechanisms share, such as a feast, a rest day, a fast day, a term day or a season. It has no effect of its own.

- `id`;
- `date`: a date expression;
- `tags`: optional. Identifiers that reports group marks by, such as `feast` or `term-day`;
- `settlement_kinds`: optional. The kinds of settlement it applies to ([M52](mechanisms.md#m52-standing)). Absent or empty, it applies to all.

A mark is a slot if its date is a `slot`.

#### Checks

Loading checks the calendar in this order, and reports the first failure, naming the field:

- The base year: a declared or world year has at least one month; every month has at least 1 day; the extra days, if any, have at least 1 day and an `id` that no month has; the leap rule names a month of the year or the extra days, has at least one rule, every `every` is at least 1, the rules repeat within 10,000 years, and they cannot leave the month with fewer than 1 day. A declared year's first day is a modern or Julian date that exists. A world year's equinoxes and solstices are days that every year has, are four different days, and fall in their seasonal order around the year.
- Each cycle: its length is at least 1; it has a name for each day and no name twice; its epoch is a date that exists, in a reckoning the calendar has.
- The lunisolar reckoning: the base year is the Earth's; there is a table or a rule; each year of the table begins on a modern or Julian date that exists and on the day after the year before ends, has 12 or 13 months of 29 or 30 days, and has an intercalary month if and only if it has 13, at a position from 2 to 13.
- Marks do not refer to one another in a loop.
- Each mark: no tag or kind of settlement is given twice, and its expression passes the checks below.

A date expression is checked against the calendar that holds it:

- Every reckoning, anchor, cycle and mark it names exists, and every month and day exists in its reckoning or cycle. A day of a month without a year may be any day the month has in some year.
- Only a lunisolar month is marked `leap`.
- A solar term's longitude is a multiple of 15 below 360.
- The ends of a range, and the day an offset counts from, are single days. An offset has `days`, `moved` or both.
- In `lunar-days`, the numbers ascend and `last`, if given, comes once, at the end.
- `every` has `years` of at least 1 and does not hold a `from-start`.
- `from-start` is held only by an obligation, and `slot` only as a mark's whole expression.

The crop a harvest anchor names, and the kinds of settlement a mark names, are references to other sections, resolved by the pass described under [References between sections](#references-between-sections).
