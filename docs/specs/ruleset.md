# The ruleset format

A ruleset is a directory, loaded from a path, that supplies the instances and parameters of the simulation's fixed set of mechanisms ([Design](../Design.md), "Rulesets"). The mechanisms themselves are specified in [mechanisms.md](mechanisms.md). This document specifies how a ruleset writes them down: the directory, the manifest and its format number, the form of every number, the conventions every file shares, the JSON Schema, and then each section of the mechanisms in turn. The code is in `crates/tenure-core/src/ruleset/`.

## The directory

A ruleset directory holds one manifest and one file for each section of the mechanisms:

```
<root>/
  ruleset.json
  time.json
  money.json
  goods.json
  production.json
  markets.json
  society.json
  work.json
  actors.json
  holdings.json
  levies.json
  credit.json
  settlements.json
  population.json
  generation.json
```

- `ruleset.json` is the manifest.
- `time.json` holds the section of time and changing rules.
- `money.json` holds the section of money and obligations.
- `goods.json` holds the goods of the section of goods and production.
- `production.json` holds the production of the section of goods and production.
- `markets.json` holds the section of markets, stocks and carriage.
- `society.json` holds the section of persons and households.
- `work.json` holds the section of work.
- `actors.json` holds the section of corporate actors.
- `holdings.json` holds the section of holdings.
- `levies.json` holds the section of levies and transfers.
- `credit.json` holds the section of credit and deficit.
- `settlements.json` holds the section of settlements and works.
- `population.json` holds vital rates, diseases and rules of movement.
- `generation.json` holds generation priors, thresholds and reference ranges.

Each section of [mechanisms.md](mechanisms.md) is one file, named for the section, except the section of goods and production, which is two: one for its goods and one for its production. Each file holds a JSON object with one key for each of its mechanisms that has parameters. A section's mechanisms are specified below under the section's own heading, and goods and production under one heading each.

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

The game never writes to a ruleset's directory, and a ruleset has no canonical form: whitespace and the order of keys are the author's. A saved run holds a copy of the ruleset, whose form is [the snapshot's](snapshots.md#the-ruleset-and-the-place).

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
- `tileset`: the [tileset](tileset.md) to draw with. The game preserves this opaque text in snapshots. The [presentation registry](presentation.md#palette) resolves it for the client and the server's distant mesh worker. The simulation never loads a tileset.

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
- a price is whole base units of money for a stated number of units of a good, one unless it says otherwise ([Prices](#prices));
- an amount of a good is in thousandths of its SI unit, or whole items for a good that is counted (`Quantity`);
- shares are in thousandths;
- days, years, months and other counts are whole numbers.

A quantity that the sources give with a fraction is therefore stated in the finer unit, as 0.65 kg is 650. Each field's schema gives its bounds, and a number outside them is an error. A number that is part of a date or the length of a month is still a number, and may carry a note and a source like any other. The format number in the manifest is not: it is a plain integer.

## Values that depend on a switch

A switch ([M3](mechanisms.md#m3-switch), [below](#switches)) is a named choice whose value can change during a run. A parameter may take a value for each of a switch's values, and an instance may be present only while a switch has certain values. Each section says which of its fields take a switched value and which of its instances may have a condition. The code is in `crates/tenure-core/src/ruleset/switch.rs`.

### Switched values

A field that takes a switched value is written either in its ordinary form or as an object with:

- `switch`: the switch it depends on;
- `values`: an object with a key for each value of the switch that has a value of its own, holding the field's value under it;
- `default`: optional. The field's value under every value of the switch not in `values`.

```json
"allowance": 60
"allowance": { "switch": "dearth", "values": { "declared": 0 }, "default": 30 }
"allowance": { "switch": "dearth", "values": { "normal": 30, "declared": { "value": 0, "note": "every hour of light is worked" } } }
```

The form applies to a field of any type, not only to numbers: a flag, a list of identifiers or an object may be switched in the same way. The two forms are told apart by the key `switch`, wherever it comes in the object, so a type whose own object has a key `switch` cannot be switched. A value under a switch, and the default, are in the field's ordinary form, so a switched value does not nest. Where a parameter depends on two switches, the instance is declared once for each value of one switch, each with a condition on it and the parameter switched on the other.

Loading checks a switched value in this order, naming the field:

- the switch is declared;
- `values` is not empty, and each of its keys is a value of the switch;
- each value of the switch is in `values` or there is a default, and there is a default only if some value of the switch is not in `values`;
- each value, in the order of the switch's values, and then the default, meets the field's own rules, such as its bounds.

So an error under a value names it as a key, as `working_time.seasons[0].allowance.values.declared`.

### Conditions

An instance that may be conditioned on a switch has an optional `when`:

- `switch`: the switch;
- `values`: the values under which the instance is present, at least one, each given once, and not every value of the switch, since a condition that always holds is no condition.

```json
"when": { "switch": "charter", "values": ["granted"] }
```

Without `when`, the instance is always present. An instance switched off creates no new obligations, and those already created stand ([M3](mechanisms.md#m3-switch)).

### What cannot vary

The declarations that fix the accounts cannot depend on a switch: the money of account and its units, the money good with its par, the goods and every field of a good except a flow good's fee, and the labour groups. Their fields keep their plain types and those instances have no `when`, so a ruleset that puts one under a switch does not match the schema and is refused when it is read. A plain number given in the switched form is refused with an error that says the number cannot depend on a switch.

Nor can the switches themselves: a switch's values, default, scope and setters are plain, so that every switched value and condition is checked against a fixed set of values. A trigger may have a condition, which is how a trigger's numbers differ from one value of a switch to another. The calendar takes no switched values, since the dates of the year ahead are resolved once; a date that differs under a switch is written as a mark for each value, each with a condition. Daylight is the sun's and does not vary.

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
- a file that is missing, is not JSON or does not match its schema, the manifest first, then the sections in the order listed under [The directory](#the-directory), ending with `settlements.json`, `population.json` and `generation.json`. JSON and schema errors include serde_json's line and column;
- a field that breaks a rule of its mechanism, section by section;
- a reference from one section to another that does not resolve, or a loop of references across sections.

Where marks, harvests, derived prices or dues refer to one another in several loops, the error names one item of one of the loops, which is always the same for the same ruleset but need not be the first in its list.

A field is named by its path from the top of its file: keys joined by `.`, and an item of a list in brackets after the list, by its identifier if it has one and otherwise by its index from 0. So

```
time.json: calendar.marks[michaelmas].date.month: 13 is not a month of the modern calendar, which are numbered 1 to 12
```

### References between sections

Sections are checked in the order of this document. Each section's checks resolve the references within it and its references to the sections checked before it: every later section's switched values and conditions name the switches of `time.json`, the needs in `goods.json` name marks of the calendar, and obligation terms name the rate tables of `money.json` and the goods of `goods.json`, recipes, crops, herds, conversions of land and common rights name the goods of `goods.json` and the marks of the calendar, and prices name the goods of `goods.json` and the recipes and crops of `production.json`, transitions name the crops of `production.json`, classes' staples name the recipes of `production.json`, and the terms of hire in `work.json` name the marks of the calendar, the switches of `time.json`, the goods of `goods.json` and the statuses of `society.json`, its labour budget names the marks of the calendar and the classes and statuses of `society.json`, its posts of kinds of establishment are checked against the recipes of `production.json` worked at them, its labour obligations name the marks of the calendar, the keys, statuses, classes and transitions of `society.json` and the goods of `goods.json`, and its kinds of institutional household name the marks of the calendar, the switches of `time.json`, the goods of `goods.json` and the statuses, classes, transitions and kinds of bond of `society.json`, and the kinds of actor in `actors.json` name the occupations, terms of hire, labour obligations and kinds of institutional household and kinds of establishment of `work.json`, the statuses and classes of `society.json`, the goods of `goods.json`, the kinds of land of `production.json`, the kinds of store and stockholding rules of `markets.json` and the marks of the calendar, and those that households join by choice are checked against the dues rungs of the ladders of wants of `society.json`, and the tenures in `holdings.json` name the statuses of `society.json`, the kinds of actor, offices and funds of `actors.json`, the labour obligations of `work.json`, the goods of `goods.json` and the marks of the calendar, and those of offices are checked against the offices of `actors.json` filled by holding, and its grants name the kinds of actor and offices of `actors.json`, the kinds of land and conversions of land of `production.json` and the statuses of `society.json`, and are checked against the transitions of `society.json` and the kinds of institutional household of `work.json` that name them, and its rules of succession name the statuses, classes and transitions of `society.json` and the kinds of actor of `actors.json` and are checked against the bonds and ladders of wants of `society.json` and the section's own tenures and assessment, and those of tenures against the labour obligations of `work.json`, and the levies in `levies.json` name the kinds of actor, offices, funds and charges of `actors.json`, the kinds of establishment and terms of hire of `work.json`, the keys, statuses, classes, dwelling shares, bonds and transitions of `society.json`, the tenures, the assessment and the price rule of `holdings.json`, the kinds of store, forms of market, kinds of leg, kinds of gateway and modes of carriage of `markets.json`, the crops, herds, kinds of land, grades and recipes of `production.json`, the goods of `goods.json`, the marks of the calendar and the switches of `time.json`, and its compulsory purchases and sales name the kinds of institutional household of `work.json`, the price rules of `markets.json` and the rate tables of `money.json` besides, and its monopolies the restrictions of `goods.json`, and its remittances the official figures of the assessment of `holdings.json`, the kinds of institutional household of `work.json` and the funds of `actors.json` that pay and receive them, and its distributions the needs of `goods.json`, the statuses and classes of `society.json`, the kinds of establishment of `work.json`, and the stockholding rules of `markets.json` and the funds of `actors.json` that supply them, and its gifts the offices, funds and kinds of institutional household of `actors.json` and `work.json` that receive them, the ladders of wants of `society.json` whose rungs give them, and the rules of succession of `holdings.json` whose free parts they take, and the rules of security and default, kinds of loan, recourse lists, deficit rules and acts of remission in `credit.json` name the rate tables of `money.json`, the classes, ladders of wants, statuses, bonds and transitions of `society.json`, the kinds of actor, bodies and funds of `actors.json`, the occupations and terms of hire of `work.json`, the stockholding rules, kinds of store and consignments of `markets.json`, the tenures and the bands of the assessment of `holdings.json`, the levies of `levies.json`, the crops of `production.json`, the goods of `goods.json`, the marks of the calendar and the switches of `time.json`, and the materials and kinds of work in `settlements.json` name the dwelling shares of `society.json`, the kinds of establishment of `work.json`, the kinds of store and kinds of leg of `markets.json` and the goods of `goods.json`. The vital rates of `population.json` refer to the flow goods of `goods.json`, the weather regions of `production.json`, the classes, statuses and rungs of `society.json`, the labour budget of `work.json`, the rules of succession of `holdings.json`, and the ground fields and kinds of settlement of `settlements.json`. References from a section to a later one, such as the money good naming a good, a harvest anchor in the calendar naming a crop in the section of goods and production, or a mark naming kinds of settlement in the section of settlements, are resolved in a final pass after every section has been read and checked. The pass resolves the crops that the calendar's harvest anchors name, the goods and crops that triggers' conditions name, the money good, the goods of the rate tables, the recipes of the mints, the forms of market, kinds of leg, kinds of gateway, classes and statuses that `goods.json` names, the classes that kinds of store and stockholding rules name in `markets.json`, and, in `society.json`, the kinds of gateway at which a bond's persons are bought and sold and the kinds of store that the terms of a bond's price or a transition's payment deliver to, and the occupations, grades of occupations, labour groups, kinds of establishment, terms of hire, labour obligations and kinds of institutional household that `time.json`, `money.json`, `goods.json`, `production.json`, `markets.json` and `society.json` name, against [`work.json`](#work), and, in `work.json`, the kinds of store that the terms of a term of hire's pay or of a labour obligation deliver to, the kinds of leg on which a labour obligation is used, and the modes of carriage whose official rate it pays, and last the kinds of actor that `time.json`, `money.json`, `goods.json`, `production.json`, `markets.json`, `society.json` and `work.json` name, the funds that `goods.json`, `production.json`, `markets.json`, `society.json` and `work.json` name, and the offices that `society.json` and `work.json` name, against [`actors.json`](#corporate-actors), and the tenures that `society.json`, `work.json` and `actors.json` name, and the grants that `society.json` and `work.json` name, and the rules of succession that give the payments of the `marriage` rungs of `society.json`, against [`holdings.json`](#holdings), and last the levies that `production.json` needs and that `markets.json`, `work.json`, `actors.json` and `holdings.json` name, and the compulsory purchases that `work.json` names, and the monopolies that the posted prices of `markets.json` need, and the remittances that `work.json` and `actors.json` name, and the distributions that `markets.json` and `actors.json` name, and the gifts that `society.json`, `actors.json` and `holdings.json` name or need, against [`levies.json`](#levies-and-transfers). It refuses a flow good as the money good, in a rate table or in a trigger on price, since a flow good has a fee but no market price and nothing is owed or paid in it, and a flow good that no cistern holds in a trigger on supply, since no store has a supply of it. It refuses a mint's recipe that is not worked in an establishment, since a mint strikes in an actor's establishments, and a recipe that makes nothing unless a mint strikes money with it. It refuses a kind of actor without members where a body is named, and dues that a rung of a ladder of wants pays to a body that households do not join by choice. It refuses a transition at the end of a term served in an office held for life or at pleasure that gives no years served, a term of hire for a term of office on which no office pays its holder, and one that an office held for life or at pleasure pays on and that gives no days of payment, since its pay would otherwise fall due only when the holder dies or is removed. It refuses an `office-ended` transition that names an office held for life, whose term ends only at the holder's death. It refuses a tenure that cannot be what names it: one closed to households where a household holds under it, or to a status that a transition giving a grant under it gives, one of no land where land is reallotted under it, one held of another than an actor that lets land or receives dues under it, and one of no offices where an office is filled by holding under it. It refuses a levy that cannot be what names it: one assigned to a fund, or from whose collection point a consignment takes goods, that is not paid to the kind of actor of the fund or the consignment; one that is neither owed nor paid in the consignment's good; a fine for days of a labour obligation not served that is not a levy on the default of a labour obligation, a relief by a duty of keep from a levy that is not a due, and either one not paid to the obligation's creditor; an heir's charge to enter that is not a levy on a succession to holdings of the tenure that regrants; and a levy granted to one fund that another is assigned, or of which its own fund takes less than all. It also refuses a recipe of the custom form whose fee no levy on the use of a facility gives; a compulsory purchase that supplies an institutional household's rations that is a sale, is made by another than the keeper, or buys a good not in the rations; a posted price of a good that no monopoly holds; a remittance that funds an institutional household and is not paid from the outside world to its keeper, is owed in days of labour or is a call; and a remittance that a fund receives or pays that is not paid to or by the fund's kind of actor, is owed in days of labour, or is paid by two charges; a distribution that a fund's charge pays for that another kind of actor gives or that gives goods from stock; and a distribution to which a stockholding rule lets stock go that is given by another kind of actor than the fund that owns under the rule, gives money or buys its goods, or does not give the rule's good or need; and a distribution from stock that no stockholding rule supplies. Last, it resolves against `credit.json` the steps of recourse at which triggers count households in `time.json`, which need a recourse list with the step unless every household takes it, or for `service` a rule of default with the step; the lenders that buy claims in `money.json`, which need a kind of loan, and the rate tables whose rates may be revised, which need a deficit rule that raises them; the stockholding rules of classes that sell at recourse in `markets.json`, which need a recourse list with a `stock` step, and of funds that do, which need a deficit rule with one, and the kinds of loan to which stockholding rules let stock go; the classes whose ladders lend in `society.json`, which need a kind of loan that their households lend under, the bonds by which persons are pledged, sold or taken for a debt, which need a rule of security that offers them, a recourse list that sells persons into them or a rule of default that takes them into service, and the transitions prompted by default, which need a kind of loan that households borrow under a rule of default, and those prompted by an act of remission, which need an act that releases a bond on their status; the kinds of loan that labour obligations arise from in `work.json`, each borrowed by households and lent by the obligation's creditor; the deficit rules that funds follow, the kinds of loan on which funds receive charges and service debt, and the funds whose surplus rules lend, in `actors.json`; the deficit rules themselves, each of which needs a fund that follows it and, with a `stock` step, stock that each fund that follows it sells at recourse; the tenures whose upkeep or levies a creditor in possession bears in `holdings.json`, which need a rule of security that hands a holding over, and the tenures whose holdings may be seized, which need a rule of default that seizes them; and the levies laid at a deficit, which need a deficit rule that lays them, the levies remitted by an act, which need an act of remission that names them, the rules of default that dues name as their remedies and the rules of security and default on which farmers owe their shortfalls in `levies.json`. It refuses a kind of loan to which a stockholding rule lets stock go that the rule's owner does not lend or that is of another good, a charge received on a kind of loan that the fund's kind of actor does not lend, debt serviced on one it does not borrow, and a fund that lends from which no kind of loan is lent. Then it resolves against `settlements.json` the hazards and kinds of work whose share destroyed or condition triggers read in `time.json`; those on which kinds of land depend and that conversions of land need in `production.json`; the kinds of store that lie in buildings in `markets.json`, each of which some building type lists; the dwellings that classes seek in `society.json`, each a share of a building type that the type is divided into; the kinds of work on which labour obligations are used and the building types that house kinds of institutional household in `work.json`; the kinds of work that funds name in `actors.json`; and the works at which levies take tolls, none of which stands on a parcel, the building types by which dues charge rent, each divided into dwellings of the rate's share, and the kinds of work that gifts pay for, in `levies.json`. The pass also resolves the campaigns that compulsory purchases and sales name in `levies.json`, and checks that campaigns use the captive bonds and campaign prompts of `society.json` and the armed-service obligations owing days of `work.json`. It checks that each grant without an occasion is named by a transition, a kind of institutional household or a campaign. It also refuses loops of references across sections: a crop whose harvest is dated by its own harvest, through marks of the calendar or the harvests of other crops, such as a crop harvested on a mark whose date is that crop's harvest. A reference to a section that is not yet part of the format is held as an identifier and is not resolved; the pass grows as the sections it names are added.

The population section checks the references of diseases and movement to earlier sections, the diseases named by vital-rates care, and the movement rules used by epidemic measures and refugee risk. At the end of the final pass, each outbreak trigger in `time.json` is checked against the diseases in `population.json`. The pass also checks that recourse that can end in leaving, evictions, appointments from outside, visiting institutional households, standing removals, hazards that displace households, building rules that expressly allow demolition, households that build a home to live in, foundations' offers and quotas and dated movement, and campaigns' captives have the corresponding movement rules. Where households move house, it checks that each step of dwelling on a ladder of wants in `society.json` has a rent in `levies.json`, as [Movement](#movement) describes.

The generation section checks priors against the land uses and herds in `production.json`, the statuses, classes and dwelling shares in `society.json`, the occupations, labour groups and kinds of establishment and institutional household in `work.json`, the kinds of actor in `actors.json`, the tenures in `holdings.json`, and the kinds of settlement, street ranks, foundations, kinds of work, building types and materials in `settlements.json`. It checks the metrics of thresholds and reference ranges against the declarations of goods, prices, recourse, classes, land kinds, diseases, ground fields and kinds of work. The final pass resolves the kinds of quarter named by statuses in `society.json` against `generation.json`.

## Time and changing rules

`time.json` holds the section of time and changing rules:

- `calendar`: the calendar ([M1](mechanisms.md#m1-calendar)).
- `working_time`: working time ([M2](mechanisms.md#m2-working-time)).
- `switches`: optional. The switches ([M3](mechanisms.md#m3-switch)).

Loading checks the calendar, then the switches, then the marks' conditions, which name switches, then working time, which names marks of the calendar and switches.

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
- `length`: its length in days, at least 1 and at most 36,525;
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
- `settlement_kinds`: optional. The [kinds of settlement](#kinds-of-settlement) it applies to ([M52](mechanisms.md#m52-standing)). Absent or empty, it applies to all.
- `when`: optional. A [condition](#conditions), such as `{"switch": "reform", "values": ["old"]}` for a feast that a reform abolishes. While it does not hold, no rule falls on the mark's days; a date expression that names the mark still finds its days through it.

A mark is a slot if its date is a `slot`.

#### The marks of a day

The simulation works out which marks a day has from the count of days alone, so any day can be asked about, in any order, and nothing is kept from one day to the next. A mark applies in a run if the kind of settlement is one of its own, and its condition holds. The day has the marks that apply and whose expression falls on it:

- A `date`, an `anchor` or an `offset` falls on the days it gives.
- A `cycle-day` falls on every day that is a whole number of cycles from the first, before the cycle's epoch as well as after it.
- A `range` falls on a day if it has begun by that day and not ended before it. A range whose first day comes again before its last does not begin a second time.
- An `every` falls on a day if the year that the day is in is one of its years, and its `date` falls on the day. A range that passes the end of the year is therefore cut there, if the next year is not one of them.
- A `slot` falls on the days that the settlement gives it, or else on those of its default. The city document has no place for a settlement's own days, so every slot has its default. One without a default never falls.

Easter is that of the Julian calendar in every year, also in those before the computus was agreed.

These are not worked out:

- a date of the declared, world or lunisolar year, and `lunar-days`;
- an equinox, a solstice, a solar term and the lunisolar new year;
- a day of a cycle whose epoch is a date of the declared year;
- an `every` in a ruleset whose base year is not the modern one;
- anything counted from one of these.

A ruleset may have them, and loads. Whether such a mark falls on a day is not known, and a system that asks is told so, rather than that it does not fall. `from-start` depends on the obligation that holds it, and no mark has it.

#### Checks

Loading checks the calendar in this order, and reports the first failure, naming the field:

- The base year: a declared or world year has at least one month; every month has at least 1 day; the extra days, if any, have at least 1 day and an `id` that no month has; the leap rule names a month of the year or the extra days, has at least one rule, every `every` is at least 1, the rules repeat within 10,000 years, and they cannot leave the month with fewer than 1 day. A declared year's first day is a modern or Julian date that exists. A world year's equinoxes and solstices are days that every year has, are four different days, and fall in their seasonal order around the year.
- Each cycle: its length is from 1 to 36,525 days; it has a name for each day and no name twice; its epoch is a date that exists, in a reckoning the calendar has.
- The lunisolar reckoning: the base year is the Earth's; there is a table or a rule; each year of the table begins on a modern or Julian date that exists and on the day after the year before ends, has 12 or 13 months of 29 or 30 days, and has an intercalary month if and only if it has 13, at a position from 2 to 13.
- Marks do not refer to one another in a loop, nor in a chain of more than 100 marks, each dated by the next. The error names the mark at which the longest chain starts.
- Each mark: no tag or kind of settlement is given twice, and its expression passes the checks below. Its condition is checked after the switches, as [above](#values-that-depend-on-a-switch).

A date expression is checked against the calendar that holds it:

- Every reckoning, anchor, cycle and mark it names exists, and every month and day exists in its reckoning or cycle. A day of a month without a year may be any day the month has in some year.
- Only a lunisolar month is marked `leap`.
- A solar term's longitude is a multiple of 15 below 360.
- The ends of a range, and the day an offset counts from, are single days. An offset has `days`, `moved` or both.
- In `lunar-days`, the numbers ascend and `last`, if given, comes once, at the end.
- `every` has `years` of at least 1 and does not hold a `from-start`.
- `from-start` is held only by an obligation, and `slot` only as a mark's whole expression.

The crop a harvest anchor names, and the kinds of settlement a mark names, are references to other sections, resolved by the pass described under [References between sections](#references-between-sections).

### Working time

Working time bounds the minutes a person can work on a day: daylight less a seasonal allowance, and stoppages on marked days, when a share of the labour of those a stoppage binds is withdrawn or the day is cut short. Working out each day's minutes is the simulation's work. Times are in minutes, the finer unit, so that an allowance of an hour and a half is 90.

```json
{
  "working_time": {
    "daylight": { "kind": "latitude" },
    "allowance": 60,
    "seasons": [
      { "mark": "winter", "allowance": { "switch": "dearth", "values": { "declared": 0 }, "default": 30 } }
    ],
    "after_dark": ["bakery"],
    "stoppages": [
      { "id": "sunday-rest", "mark": "sunday", "share": 1000, "markets_close": true },
      {
        "id": "michaelmas-fair",
        "when": { "switch": "charter", "values": ["granted"] },
        "mark": "michaelmas",
        "occupations": ["labourer"],
        "area": "town",
        "share": 500
      }
    ]
  }
}
```

- `daylight`: how long the day is light, an object whose `kind` is one of:
    - `latitude`: daylight at the city's latitude, which is a fact of the city, through the base year; in a world year it follows the fraction of the year elapsed between its equinoxes and solstices.
    - `table`: `months`, the minutes of daylight in each month of the base year, in order, with one more entry for the extra days of a year that has them; each at most 1440.
- `allowance`: optional, 0 if absent. The minutes of daylight not worked on a day that falls in no season, at most 1440. A switched value.
- `seasons`: optional. Allowances by season, in order of preference: a day takes the allowance of the first season whose mark it falls in. Each has:
    - `mark`: the mark whose days are the season, given once in the list;
    - `allowance`: the minutes of daylight not worked, at most 1440. A switched value.
- `after_dark`: optional. The kinds of establishment that may work or trade after dark ([M30](mechanisms.md#m30-occupation-and-posts)), each given once; absent, none may. A switched value. What a body forbids its members is a parameter of the body ([M35](mechanisms.md#m35-corporate-actor)).
- `stoppages`: optional. The stoppages, each a rule on a mark. A stoppage may have a [condition](#conditions).

A day's working minutes are its daylight less its allowance, and never fewer than 0. The days anyone works in a year are a result of hiring, not a parameter.

#### Stoppages

A stoppage has:

- `id`;
- `when`: optional. A [condition](#conditions).
- `mark`: the mark on whose days it falls.
- `establishment_kinds` and `occupations`: optional. Whom it binds: whoever works in an establishment of one of the kinds or at one of the occupations ([M30](mechanisms.md#m30-occupation-and-posts)), each given once. With neither, it binds everyone. No stoppage takes anything from the [care of the herds](economy.md#work-on-land).
- `area`: optional. `town`, the settlement on the city plane, or `country`, the rural units. Absent, it binds both.
- `share`: optional, 0 if absent. The share of their labour withdrawn, in thousandths, at most 1000. A switched value.
- `cut`: optional, 0 if absent. The minutes cut from the end of the day, at most 1440. A switched value.
- `markets_close`: optional, false if absent. Whether markets close. A switched value.
- `owed_labour`: optional, false if absent. Whether owed labour ([M33](mechanisms.md#m33-labour-obligation)) may be called. A switched value.

The withdrawn minutes are not delivered and their day wages are not paid; hire by the term is paid as usual ([M2](mechanisms.md#m2-working-time)).

#### Checks

Loading checks working time in this order, and reports the first failure, naming the field:

- A daylight table has one entry for each month of the base year and one for its extra days, if it has them, and each is at most 1440.
- The allowance is at most 1440 under every value.
- Each season: its mark is not a season earlier in the list and is a mark of the calendar, and its allowance is at most 1440 under every value.
- No kind that works after dark is given twice under any value.
- Each stoppage: its condition, its mark is a mark of the calendar, no kind of establishment or occupation is given twice, its share is at most 1000 and its cut at most 1440 under every value, and its flags are switched values that check.

Every switched value and condition is checked as [above](#values-that-depend-on-a-switch). The kinds of establishment and the occupations are declared in [`work.json`](#work) and resolved by the pass described under [References between sections](#references-between-sections).

### Switches

A switch is a named choice with two or more values, declared by the ruleset and set from outside it: by the scenario, by a command, or by a trigger, a rule by which each actor of a kind sets the switch while a condition holds. Changing a switch is not changing the ruleset: the values are declared in the ruleset, the value in force is run state, and each change is journalled as a command and takes effect at a day boundary. The ruleset gives the switches and their triggers; evaluating a trigger's condition, its delay and its end, and setting the switch, are the simulation's work, specified with the simulation.

```json
{
  "switches": [
    {
      "id": "dearth",
      "values": ["normal", "declared"],
      "default": "normal",
      "scope": "jurisdiction",
      "set_by": ["command", "player-command"],
      "triggers": [
        {
          "id": "dear-bread",
          "actor_kind": "commune",
          "condition": { "kind": "price", "good": "wheat", "multiple": { "above": 2000 }, "days": 14 },
          "ends": { "kind": "next-harvest" },
          "delay": 3,
          "value": "declared",
          "scenario": "raises-finding"
        }
      ]
    }
  ]
}
```

A switch has:

- `id`, by which switched values and conditions name it;
- `values`: its values, at least two, each an identifier given once;
- `default`: the value in force until something sets another, one of `values`;
- `scope`: optional, `run` if absent. Whether one value is held for the run (`run`), one for each place (`place`), or one for each actor's jurisdiction (`jurisdiction`). A switch held for each place may be a [standing](#standings), which `settlements.json` gives the rest of.
  A switch held for the run has no triggers, since a trigger is an actor setting the value of its own jurisdiction, or of each place in it. A trigger on a switch held for each place is applied to each place of the actor's jurisdiction, reads its condition there and sets the value for that place, as a grantor's rule grants a standing to a place whose households pass a number.
- `set_by`: optional. Who besides its triggers may set it, each given once:
    - `scenario-start`: the scenario, at the start of the run, as a regional variant;
    - `scenario-schedule`: the scenario, by a schedule of dates;
    - `command`: a command in Builder mode;
    - `player-command`: a player's command in Scenario mode.
- `triggers`: optional. Its triggers. A switch with triggers may be set by them; a switch with neither triggers nor `set_by` is refused, since nothing could set it.

#### Triggers

A trigger is a rule on a kind of actor, which each actor of the kind applies in its jurisdiction, or in each place of it for a switch held for each place:

- `id`, unique among the switch's triggers;
- `actor_kind`: the kind of actor ([M35](mechanisms.md#m35-corporate-actor));
- `when`: optional. A [condition](#conditions) on a switch, under which the trigger is in force. A trigger whose numbers differ from one value of a switch to another is written as one trigger for each, each with a condition.
- `condition`: the condition on which the actor acts.
- `ends`: what ends it.
- `delay`: optional, 0 if absent. The days from the condition's holding to the switch's being set.
- `value`: the value it sets, one of the switch's values.
- `scenario`: optional, `acts` if absent. In Scenario mode, `acts` sets the switch as in Builder mode, and `raises-finding` raises a finding for the player, who may take the measure in the trigger's place. A trigger raises a finding only on a switch that `set_by` lets a player set with `player-command`.

A threshold is an object with one key, `above` or `below`, holding a number: `{"above": 2000}`. A condition is measured in the actor's jurisdiction, or in the place for a switch held for each place, and is an object whose `kind` is one of the following. Only `households`, `revenue`, the actor's revenue from the place, `arrears`, owed by those in the place, and `work`, the actor's works in the place, can be measured in a place, so a trigger on a switch held for each place has one of these four.

- `price`: a good's price: `good`, which is not a flow good; exactly one of `multiple`, a threshold on the price in thousandths of the good's reference price ([M18](mechanisms.md#m18-price-rule)), at least 1, and `amount`, a threshold on the price of one unit in money; and `days`, optional, 1 if absent, the days in a row it must hold, at least 1.
- `supply`: the days a good in the actor's stores would last at the jurisdiction's use: `good`, which is not a flow good that no cistern holds, and `days`, a threshold.
- `harvest`: the assessed harvest of a crop on the jurisdiction's units ([M15](mechanisms.md#m15-harvest-variation)): `crop` and `factor`, a threshold on the harvest factor in thousandths.
- `households`: the count of households in the jurisdiction: `count`, a threshold.
- `revenue`: the actor's revenue in the last completed month: `amount`, a threshold in money.
- `arrears`: the arrears owed to the actor by those in its jurisdiction: `amount`, a threshold in money.
- `work`: the condition of the worst of the actor's works of a kind ([M55](mechanisms.md#m55-work)): `work_kind` and `condition`, a threshold in thousandths of sound, at most 1000.
- `hazard`: the share a hazard destroyed in its last occurrence ([M58](mechanisms.md#m58-hazard)): `hazard`; `of`, `buildings` or `land`; and `share`, a threshold in thousandths, at most 1000.
- `outbreak`: an outbreak of an epidemic disease ([M61](mechanisms.md#m61-disease)). Give its `disease` and set `at` to `here` for the jurisdiction or `behind-gateway` for behind one of its gateways ([M23](mechanisms.md#m23-gateway-and-outside-market)). The latter requires at least one gateway in the disease's `entry.gateways`.
- `recourse`: the count of households in the jurisdiction at a step of recourse ([M50](mechanisms.md#m50-recourse)): `step`, the kind of a step of the [recourse lists](#recourse) of households, such as `bind`, not of a fund's deficit rule, or `service`, for households with a member in service for a debt under a [rule of default](#rules-of-default), and `households`, a threshold.

What ends a trigger is an object whose `kind` is one of:

- `next-harvest`: the jurisdiction's next harvest;
- `outbreak`: the outbreak named in the condition ends. This end requires an `outbreak` condition;
- `margin`: the condition's measure back on the other side of its threshold by `margin`, in thousandths of the threshold, at most 1000. Every condition but `outbreak` has a threshold; an outbreak has none, so it cannot end by a margin;
- `term`: `days` from the switch's being set, at least 1.

#### Checks

Loading checks each switch in the order the ruleset gives them, and reports the first failure, naming the field:

- It has at least two values, none given twice, and its default is one of them.
- No setter is given twice, and it has a setter or a trigger.
- A switch with triggers is held by jurisdiction or for each place, and a trigger on a switch held for each place has a condition that can be measured in a place.
- Each trigger: its condition, if it has one; its condition's bounds: a price has exactly one of `multiple` and `amount`, a multiple and a run of days are at least 1, and a work's condition and a hazard's share are at most 1000; its end: a margin ends only a condition with a threshold and is at most 1000, and a term is at least 1 day; its value is one of the switch's values; and it raises a finding only if the switch is set by `player-command`.

The kinds of actor, goods, crops and steps of recourse that triggers name are resolved by the pass described under [References between sections](#references-between-sections). The same pass resolves their kinds of work and [hazards](#hazards) against `settlements.json` and their [diseases](#diseases) against `population.json`.

## Money and obligations

`money.json` holds the section of money and obligations:

- `money_of_account`: the money of account ([M4](mechanisms.md#m4-money-of-account)).
- `money_good`: optional. The money good ([M5](mechanisms.md#m5-money-good)).
- `mints`: optional. The mints ([M6](mechanisms.md#m6-mint)).
- `obligations`: optional. The sale of claims ([M7](mechanisms.md#m7-obligation)).
- `rate_tables`: optional. The rate tables and their reckoning units ([M8](mechanisms.md#m8-rate-table)).

The terms on which each kind of obligation is denominated and settled are not in this file: they are part of every instance that creates obligations, such as a wage, a rent, a levy or a loan, and are written in the [form below](#obligation-terms), which every section shares.

Loading checks the section after time and changing rules, whose switches it names, in the order of the list above.

```json
{
  "money_of_account": {
    "base_unit": "hundredth-denier",
    "units": [
      { "id": "denier", "base_units": 100 },
      { "id": "sou", "base_units": 1200 },
      { "id": "livre", "base_units": 24000 }
    ],
    "accounts_in": "livre"
  },
  "money_good": {
    "good": "silver",
    "par": 22
  },
  "mints": [
    {
      "id": "royal-mint",
      "recipe": "strike-deniers",
      "actor_kind": "crown",
      "face_value": { "switch": "coinage", "values": { "sound": 24000, "debased": 30000 } },
      "quota": 2400000
    }
  ],
  "obligations": {
    "claims": {
      "buyers": [{ "kind": "occupation", "occupation": "money-changer" }, { "kind": "lenders" }],
      "discount": { "per_year": 80, "by_issue": [{ "multiple": 1000, "share": 100 }] }
    }
  },
  "rate_tables": {
    "reckoning_units": [{ "id": "livre-tournois" }],
    "tables": [
      {
        "id": "lords-rates",
        "posted_by": "lord",
        "entries": [
          { "good": "wheat", "rate": { "kind": "fixed", "price": { "money": 100, "per": 4 } }, "bounds": { "below": 200, "above": 500 } },
          { "unit": "livre-tournois", "rate": { "kind": "scenario", "default": 19200 } }
        ]
      }
    ]
  }
}
```

### Prices

A price is written as whole base units of money for a stated number of units of a good, so that no price needs a fraction. A unit is the good's SI unit, such as the kilogram or the litre, or one item of a good that is counted ([M9](mechanisms.md#m9-good)). A price is either a [number](#numbers), the base units for one unit, or an object:

- `money`: the base units, a number, at least 1;
- `per`: optional, 1 if absent. The number of units they buy, a number, at least 1.

```json
120
{ "money": 1, "per": 400 }
```

The first is 120 base units a kilogram, or an item; the second is 1 base unit for 400 kilograms, or 400 items. A price that the sources give as a fraction of a base unit for one unit is written for as many units as make it whole, so the base unit must divide only the price of some whole number of units ([M4](mechanisms.md#m4-money-of-account)).

The simulation holds one price for each good as money per thousandth of an SI unit, or per item, with 32 fractional bits (`tenure_core::fixed::Price`). Loading divides a price from the ruleset into that form once, rounding to the nearest 2⁻³² of a base unit with halves rounded to even, which is the rule of `tenure_core::fixed` for every price. The precision of the price and the rounding of a price times a quantity are therefore the simulation's, not parameters of the ruleset. Because a price is checked before the goods it prices are known, it must suit any good: it is less than 2³¹ base units for one item, the highest price the simulation holds, and at least half of 2⁻³² of a base unit for a thousandth of an SI unit, so that it does not round to nothing.

### The money of account

The money of account is the units in which every sum is stated and the base unit in which every sum is held. Every amount of money in the ruleset is a whole number of base units.

- `base_unit`: the name of the base unit, an identifier, such as `hundredth-denier`. It is finer than any coin.
- `units`: optional. The named units, each with an `id` and its number of `base_units`, at least 1. A named unit need not be a coin. A word the period used for different counts is a unit for each count, and a second money at a fixed rate is further named units.
- `accounts_in`: the unit accounts and reports are kept in, a named unit or the base unit.

Because a named unit is a whole number of base units, the base unit divides it, and because a price is a whole number of base units for some number of units, the base unit divides it too.

### The money good

The money good is the good the money is made of, which converts to and from money at par. A ruleset has at most one.

- `good`: the good ([M9](mechanisms.md#m9-good)), which is not a flow good.
- `par`: the base units of money to a thousandth of the good's SI unit, or to one item of a good that is counted, at least 1 and less than 2³¹, the highest price the simulation holds. Conversion at par is therefore exact in both directions.

`par` is per thousandth of the SI unit, while every price is per unit. In the example, a par of 22 base units a gram is 22,000 a kilogram. An outside market may sell and buy the money good at prices of its own ([Outside markets](#outside-markets)).

Money and the money good convert into each other at par wherever an obligation is settled, with no rate table and no rate.

### Mints

A mint is a recipe whose product is money, struck from the issue account at face value. Its inputs, labour and venue are those of a recipe ([M13](mechanisms.md#m13-recipe)), which `production.json` declares, and the mint adds what makes its product money:

- `id`;
- `when`: optional. A [condition](#conditions).
- `recipe`: the [recipe](#recipes) whose batch the mint works, which is worked in an establishment. Its outputs, if it has any, are made alongside the money.
- `actor_kind`: the kind of actor ([M35](mechanisms.md#m35-corporate-actor)) in whose establishments alone the recipe may be worked.
- `face_value`: the money a batch comes to, at least 1. A switched value, so that a debasement, the same metal struck at a higher face, is a value of a switch.
- `quota`: the most money the mint may strike in a year, at least 1. A switched value.

### Obligations

An obligation is a row of the ledger, which is run state. The ruleset gives the terms of each kind of obligation where it declares the instance that creates it, and here the rules for the sale of claims, rows whose creditor's side can be transferred:

- `claims`:
    - `buyers`: who buys claims, at least one, each given once: `{"kind": "occupation", "occupation": ...}` for dealers of an occupation ([M30](mechanisms.md#m30-occupation-and-posts)), and `{"kind": "lenders"}` for the lenders of [M48](mechanisms.md#m48-loan).
    - `discount`: the discount from a claim's face, which is the sum of:
        - `per_year`: optional, 0 if absent. Thousandths of the face for each year to the claim's due date. A switched value.
        - `by_issue`: optional. Steps of the discount by the issuer's outstanding claims, measured as a multiple of its yearly revenue. Each step has `multiple`, in thousandths of the yearly revenue, and `share`, the discount in thousandths of the face, at most 1000. The multiples ascend and the shares do not fall from step to step. The discount is the share of the last step whose multiple the issuer's claims reach, and 0 below the first. A switched value.

  The discount for time is prorated by days: `per_year` times the days from the day of sale to the due date, over the length in days of the base year ([The base year](#the-base-year)) that holds the day of sale, including its leap days and any extra days. The lunisolar reckoning is a way of writing dates and does not set the length of a year. A claim already overdue has no time to run, so its discount for time is 0, as is that of a claim due on presentation or never, which is discounted by the second part alone. An issuer with outstanding claims and no yearly revenue is at the last step. The two parts are summed exactly, the sum is capped at the face, and the price paid, the face less the discount, is rounded once to the nearest base unit, with halves rounded to even.

A transferable obligation in a ruleset without `claims` still passes with what holds it, as on a death or the transfer of a holding, but is never sold.

#### Obligation terms

The terms of an obligation say what its amount is stated in, how the amount is divided into parts when a row is created, in what else each part may be settled and who chooses, when it falls due, where goods are delivered and who carries them, and whether the creditor's side can be sold. The amount, and when rows are created, are the instance's. Each section that holds terms says which of its instances have them. The code is in `crates/tenure-core/src/ruleset/obligation.rs`.

```json
{
  "denomination": { "kind": "money" },
  "components": [
    { "share": 700, "denomination": { "kind": "money" } },
    { "share": 300, "denomination": { "kind": "good", "good": "wheat" }, "rate": { "kind": "table", "table": "receivers-rates" } }
  ],
  "settlement": {
    "media": [{ "denomination": { "kind": "good", "good": "millet" }, "rate": { "kind": "market", "factor": 1100 } }],
    "chosen_by": "payer"
  },
  "due": { "kind": "mark", "mark": "michaelmas" },
  "delivery": { "place": { "kind": "store", "store_kind": "granary" }, "distance": 40000 }
}
```

- `denomination`: what the amount is stated in.
- `components`: optional. The parts the amount is divided into when a row is created, at least one, each with:
    - `share`: the share of the amount, in thousandths, at least 1; the shares sum to 1000;
    - `denomination`: what the part is stated in, given once in the list;
    - `rate`: the [conversion](#conversions) from the obligation's denomination into the part's. A part in another denomination than the obligation's has one, unless the two are money and the money good, which convert at par; no other part has one.

  Absent, the whole is one part in the denomination. A switched value.
- `settlement`: optional. What else each part may be settled in. Absent, a part is settled only in its own denomination. A switched value.
    - `media`: the media of settlement in the chooser's order of preference, at least one, each a `denomination` of money or a good, given once in the list, and a `rate` that converts a part into it. A medium is not the denomination of every part. It has a rate unless every part in another denomination converts into it at par, and then it has none.
    - `chosen_by`: `payer` or `payee`, whose preference the order of the media is.
- `due`: optional. When a row falls due: a [date expression](#date-expressions), which may count `from-start` by at least 1 day; `{"kind": "on-presentation"}`, when the holder presents it at the fund that redeems it, for a claim that has `redeemed`; or `{"kind": "never"}`, for a row that is never due and so never in arrears, such as the capital of a perpetual rent charge. Absent, a row falls due on the day it is created. A row falls due on the first day the expression gives strictly after the day the row is created; where that day lies in a range of days, such as a range or a mark that is one, it falls due on the last day of the range.
- `delivery`: optional. Where goods are delivered and who carries them. Only terms under which a good is owed or paid have it; absent, the payer carries the goods to the payee. A switched value.
    - `place`: `{"kind": "payee"}`, the payee's store; `{"kind": "payer"}`, the payer's store, or the field for a crop, where the payee takes them; or `{"kind": "store", "store_kind": ...}`, the payee's nearest store of a kind ([M20](mechanisms.md#m20-store)), such as a depot.
    - `carriage`: optional, `payer` if absent. Who bears the carriage, `payer` or `payee`.
    - `distance`: optional. The distance in metres, at least 1, beyond which the payer's duty to carry ends. Only a delivery the payer carries to a place other than its own has it; absent, the duty has no limit.
- `transferable`: optional, false if absent. Whether the creditor's side can be transferred, which makes each row a claim that may be sold.
- `redeemed`: optional. For a claim on an actor that is payable on presentation, such as a note: `fund`, the [fund](#funds) of the issuer that redeems it, which some kind of actor declares, as far as the fund holds what the claim is payable in. A redeemed claim is transferable, is due `on-presentation`, has no `components` and no `settlement`, and is payable in its denomination, which is money or a good, since a fund holds nothing else.

A denomination is an object whose `kind` is one of:

- `money`: the money of account, in base units;
- `good`: `good`, in thousandths of its SI unit or in items. It is not a flow good, which is used the day it is taken, so that nothing is owed or paid in it;
- `reckoning-unit`: `unit`, a reckoning unit of the rate tables, in thousandths of the unit;
- `labour`: `group`, days of a labour group ([M32](mechanisms.md#m32-labour-budget)), in thousandths of a day. The group is declared in [`work.json`](#labour-groups), against which the section that holds the terms resolves it.

An amount of labour is in thousandths of a day, not whole days, because a share of a whole number of days, such as three tenths of 5 days, need not be whole, and because a day served in part is credited as that fraction of the day ([M7](mechanisms.md#m7-obligation)).

Nobody holds a reckoning unit or pays in days of labour as a medium, so a medium is money or a good, and terms with a part in a reckoning unit, under any value of the components, have a settlement, so that the part can be paid.

The denomination of an obligation cannot depend on a switch: a row stays in its denomination until settled, and an instance whose denomination differs from one value of a switch to another is declared once for each value, each with a condition.

##### Conversions

A `table` or `market` conversion values each side in money and gives as much of the other side as the same money buys: money at its amount, the money good at par, and a good or a reckoning unit at a rate. So a quantity owed in one good and paid in another is the quantity times the ratio of their rates. Money and the money good convert at par with no conversion at all. A conversion is an object whose `kind` is one of:

- `table`: `table`, a rate table, which has an entry for every good and reckoning unit on either side other than the money good.
- `market`: each side at its market price, with the amount paid multiplied by `factor`, in thousandths, from 1 to 1,000,000. The factor applies once, to the side being paid, so that it does not cancel between two goods: rice owed and settled in millet at a factor of 1100 is paid in 1.1 times the millet that the rice is worth at market prices. Neither side is a reckoning unit, which has no market price.
- `day-rate`: what a day of labour comes to, by exactly one of `per_day`, at least 1, an amount in the denomination it is converted into: base units of money, or thousandths of a good's SI unit or items of a counted good; and `wage_factor`, a share of the reference day wage of the [labour group](#labour-groups) whose days are converted, in thousandths, from 1 to 1,000,000, which converts into money only. It converts only out of days of labour, and only into money or a good.

Days of labour are converted only out of, by a day rate, as a labour obligation commuted into money or a good is ([M33](mechanisms.md#m33-labour-obligation)). Nothing is converted into days of labour, which are served, not paid.

##### Amounts and rounding

When a row is created, its amount is divided among the parts in proportion to their shares by the largest-remainder method of `tenure_core::fixed` (`apportion`), in the unit of the obligation's denomination, so that the parts sum exactly to the amount. Each part's share is then converted into the part's denomination at the rates of the day the row is created, and the row keeps the part in that denomination until it is settled. A part that comes to nothing, such as a share too small for one item of a counted good, is dropped, and its share goes to the largest remaining part, the earliest of equal parts, before that part is converted. If every part comes to nothing, the row is not created. Dropping a part keeps the row's value whole, which a part of zero items would lose, and moves it to the part least changed by it.

A part is settled at the rates of the day it is settled. The part's own denomination and the media are tried in the chooser's order: the media in the order given, with the part's own denomination first unless it is itself a medium, in which case it takes that place in the order. Each takes as much of what remains of the part as the payer holds of it, so a part may be paid in several media, and what remains after the last stands as arrears in the part's denomination.

A conversion is computed exactly from the rates and rounded once, to the nearest base unit, thousandth of a unit or item of what it converts into, with halves rounded to even, which is the rule of `tenure_core::fixed`. A conversion from one good into another is not rounded to money on the way.

##### Checks

Loading checks terms in this order, and reports the first failure, naming the field:

- The denomination: a good is declared and is not a flow good, and a reckoning unit is declared.
- The components, under every value: there is at least one part; each share is from 1 to 1000; each denomination checks as the obligation's does and is not given twice; a part has a rate exactly when it is in another denomination than the obligation's and the two are not money and the money good, and the rate is a conversion that checks; the shares sum to 1000.
- The settlement, under every value: there is at least one medium; each denomination checks as the obligation's does, is money or a good, is not given twice, and is not the denomination of every part; a medium has a rate exactly when some part, under any value of the components, is in a denomination that converts into it other than at par, and the rate converts each such part into it. Without a settlement, no part is in a reckoning unit under any value of the components.
- A conversion converts nothing into days of labour, and days of labour only at a day rate; a table exists and has an entry for each good, other than the money good, and each reckoning unit on either side; a market conversion has no reckoning unit on either side and a factor from 1 to 1,000,000; a day rate converts out of days of labour into money or a good, and gives exactly one of an amount a day, at least 1, and a share of the day wage, from 1 to 1,000,000, which converts into money only.
- The due date is a date expression that checks, held by an obligation, and not `from-start` with 0 days, which would never fall due strictly after the row is created; a row due on presentation is redeemed.
- The delivery: a good is owed or paid under some value of the components or the settlement; under every value, a distance is at least 1 and is given only when the payer bears the carriage to a place other than its own.
- A redeemed obligation is transferable, due on presentation, without components, in money or a good, and without a settlement.

### Rate tables

A rate table is a list of official rates at which goods and reckoning units convert to money in settling obligations. It does not set market prices. `rate_tables` has:

- `reckoning_units`: optional. The reckoning units, each with an `id`: named units that nobody holds, such as a second money at a moving rate, declared so that obligations can be stated in them.
- `tables`: optional. The rate tables.

A table has:

- `id`;
- `posted_by`: optional. The kind of actor ([M35](mechanisms.md#m35-corporate-actor)) that posts it. Absent, the ruleset posts it.
- `entries`: at least one, each with:
    - `good` or `unit`, exactly one: the good ([M9](mechanisms.md#m9-good)), which is neither the money good nor a flow good, or the reckoning unit. Each is given once in the table.
    - `rate`: an object whose `kind` is one of:
        - `fixed`: a [price](#prices) as `price`, for a reckoning unit the base units for `per` of the unit;
        - `scenario`: a table of rates by date that the scenario gives, and `default`, a price. The rate on a day is the scenario's latest rate on or before it, and `default` where the scenario gives no table for the entry or the day is before its first date;
        - `market`: for a good only, its market price times `factor`, in thousandths, from 1 to 1,000,000.

      A switched value.
    - `bounds`: optional. How far the poster may revise the rate, at the `rates` step of its [deficit rule](#deficit-rules) ([M50](mechanisms.md#m50-recourse)), which the final pass checks it has: `below`, in thousandths of the rate the table gives, at most 999, so that a revised rate is never 0; and `above`, in the same thousandths, at most 1,000,000. A fixed price raised by `above` is still below the highest price the simulation holds, and lowered by `below` still does not round to nothing ([Prices](#prices)). Only an entry of a table an actor posts has bounds, and a rate the scenario gives is not revised.

An amount in a reckoning unit is held in thousandths of the unit, as an amount of a good measured in an SI unit is, so its price is divided into a price per thousandth on load in the same way ([Prices](#prices)).

Each actor of the kind that posts a table keeps its own copy, which it revises within the bounds. A conversion by the table reads the copy of the payee, if the payee is an actor of that kind; otherwise of the payee's nearest overlord of that kind; otherwise of the actor of that kind in whose jurisdiction the payee is. Where there is none, it reads the rates as the table gives them.

A rate table has no condition: a rate that changes under a switch is a switched value of its entry, so that an obligation that names the table always finds a rate.

### Checks

Loading checks the section in this order, and reports the first failure, naming the field:

- The money of account: no named unit has the base unit's name, each has at least 1 base unit, and the unit of account is the base unit or a named unit.
- The money good: its par is at least 1 and less than 2³¹.
- Each mint: its condition, and its face value and quota are at least 1 under every value.
- The sale of claims: there is at least one buyer and none is given twice; the discount for each year is a switched value that checks; and the steps of the discount by issue have shares of at most 1000, ascending multiples and shares that do not fall, under every value.
- Each rate table: it has an entry; each entry has a good or a reckoning unit but not both, the good is not the money good and the reckoning unit is declared, and neither has an earlier entry; its rate is a fixed price that checks, the scenario's with a default price that checks, or for a good a market factor from 1 to 1,000,000, under every value; and it has bounds only in a table an actor posts, for a rate that is not the scenario's under any value, with `below` at most 999 and `above` at most 1,000,000, and with a fixed price that still checks when raised by `above` or lowered by `below`.

A price checks if its money and `per` are at least 1, and it is within the bounds under [Prices](#prices).

Every switched value and condition is checked as [above](#values-that-depend-on-a-switch). The money good, the goods of the rate tables, neither of which is a flow good, and the recipes of the mints are resolved by the final pass described under [References between sections](#references-between-sections), since the sections of goods and production are checked after this one; obligation terms, which later sections hold, are checked against the section of goods directly. The occupations that buy claims are resolved against [`work.json`](#work) by the same pass, and the lenders that buy claims need a kind of loan in [`credit.json`](#credit-and-deficit). The kinds of actor of the mints and of the rate tables that an actor posts are resolved against [`actors.json`](#corporate-actors) by the same pass. The kinds of actor, kinds of store, kinds of fund and labour groups that obligation terms name are references to other sections, resolved with the references of the section that holds the terms.

## Goods

`goods.json` holds the goods of the section of goods and production:

- `goods`: the goods ([M9](mechanisms.md#m9-good)), flow goods ([M10](mechanisms.md#m10-flow-good)) among them, at most 100 in all.
- `needs`: optional. The needs ([M11](mechanisms.md#m11-need)).
- `restrictions`: optional. The restrictions ([M12](mechanisms.md#m12-restriction)).

Loading checks the section after money and obligations, in the order of the list above. Its needs name marks of the calendar, its restrictions' dates are days of the calendar, and its fees and conditions name switches. The code is in `crates/tenure-core/src/ruleset/goods.rs`.

```json
{
  "goods": [
    {
      "id": "wheat",
      "unit": "kilogram",
      "mass": 1000,
      "keeping": { "share": 100, "days": 365 },
      "measures": [{ "id": "setier", "quantity": 117000 }]
    },
    { "id": "rye", "unit": "kilogram", "mass": 1000 },
    { "id": "hay", "unit": "kilogram", "mass": 3000 },
    { "id": "ox", "unit": { "count": "head" }, "mass": 500000, "capital": true, "livestock": { "fodder": { "need": "fodder", "per_day": 8000 } } },
    { "id": "well-water", "unit": "litre", "mass": 1000, "flow": { "carried": true } },
    { "id": "bath", "unit": { "count": "attendance" }, "flow": { "fee": [{ "classes": ["poor"] }, { "price": 50 }] } }
  ],
  "needs": [
    {
      "id": "bread-grain",
      "members": [{ "good": "wheat", "quantity": 1000 }, { "good": "rye", "quantity": 1050 }],
      "preferences": [{ "classes": ["labourer"], "order": ["rye", "wheat"] }]
    },
    { "id": "fodder", "members": [{ "good": "hay", "quantity": 1000 }] }
  ],
  "restrictions": [
    {
      "id": "bakers",
      "goods": ["wheat", "rye"],
      "act": "sell-retail",
      "place": { "kind": "jurisdiction", "actor_kind": "commune" },
      "favoured": [{ "kind": "members", "actor_kind": "bakers-guild" }],
      "others": { "kind": "fee", "fee": { "kind": "share", "share": 50 }, "payee": { "actor_kind": "bakers-guild", "fund": "box" } },
      "compliance": 900,
      "leak_factor": 1200
    }
  ]
}
```

A good's group and its price rule ([M18](mechanisms.md#m18-price-rule)) are in [`markets.json`](#markets-stocks-and-carriage).

### Goods

A good is a kind of thing held in stocks. A good is tracked only where a household, an establishment or a levy treats it differently from the goods around it, and a grade that is treated differently is a separate good. A good has:

- `id`;
- `unit`: the unit it is measured or counted in. A measured good's unit is one of `kilogram`, `litre`, `cubic-metre`, `metre` and `square-metre`, and every amount of it is in thousandths of that unit. A counted good's unit is an object naming one item, such as `{"count": "head"}` for livestock, `{"count": "pair"}` or `{"count": "tonne-of-burden"}` for boats, and every amount of it is in whole items.
- `mass`: the chargeable mass of one unit in grams, at least 1, on which carriage is charged: its mass, or more for a bulky good such as firewood, charcoal or hay, which fills a cart or a hold before it reaches the load's weight. A good measured in kilograms therefore has at least 1000. Every good that carriers can take has a mass, and a flow good that they do not take has none.
- `keeping`: optional. The share lost in a household's store, a [loss](#losses); a store's own rate replaces it ([M20](mechanisms.md#m20-store)). Absent, nothing is lost in store.
- `wear`: optional. The share of a durable lost in use, a [loss](#losses). Absent, it does not wear.
- `livestock`: optional. For livestock, which is counted by head and can walk to market: `fodder`, the fodder a head needs each day when there is no grazing, with `need`, the [need](#needs) its fodder fills, and `per_day`, the amount of the need a head takes each day, in thousandths of a unit of the need, at least 1. Livestock's unit is a count.
- `capital`: optional, false if absent. Whether the good can serve as an unconsumed input of a recipe or of carriage, as draught animals, ploughs and boats do.
- `measures`: optional. The period's measures of the good, for reading sources and printing reports: each with an `id`, such as `bushel`, and the `quantity` of the good in one measure, in thousandths of its unit or in items, at least 1. Amounts in the ruleset and in the simulation are in the good's unit, never in a measure.
- `flow`: optional. Present, the good is a [flow good](#flow-goods).

No field of a good depends on a switch but the fee of a flow good, and a good has no condition.

#### Losses

A loss is a share lost over a number of days, so that both slow and fast losses are whole numbers:

- `share`: the share lost, in thousandths, from 1 to 1000;
- `days`: the days over which it is lost, at least 1.

So a tenth of a store of grain lost in a year is `{"share": 100, "days": 365}`, and half of a catch of fresh fish lost in a day is `{"share": 500, "days": 1}`. The simulation loses a stock at the steady daily rate that comes to the share over the days. How each day's loss on a stock held in whole thousandths or items is rounded, including for a counted good and for a share of 1000, is fixed by the simulation and is not a parameter of the ruleset, as the arithmetic of the lunisolar rule is not.

### Flow goods

A flow good exists only as a daily capacity, at a facility or in a practitioner's working day, and is never stocked: water at a well, a bath, a healer's attendance. Each day the capacity is allotted among those who seek it; what is taken is used that day, and what is not is lost. Its capacity is a parameter of the facility, building type or water network that provides it, or for a service the days of its practitioners, and not of the good. `flow` has:

- `fee`: optional. What a user pays: a list of rows, tried in order, of which the first that matches the user applies. A switched value. Each row has:
    - `classes`: optional. The classes ([M27](mechanisms.md#m27-class)) of user it applies to, each given once. Absent, it applies to every class.
    - `needs`: optional. The needs on whose occasion it applies, each given once and each with the good as a member. Absent, it applies whatever the need.
    - `price`: optional. A [price](#prices) for each unit of the good. Absent, those the row matches pay nothing.

  A user whom no row matches pays nothing, and without a fee the good is free. A row with neither classes nor needs matches every user, so it can only be the last, and no row matches only users that an earlier one also matches, the classes and needs each lists being compared as sets.
- `carried`: optional, false if absent. Whether carriers may take the good and sell it on, which is counted once, on delivery.
- `cistern`: optional, false if absent. Whether a cistern may hold the good as a stock.

A flow good does not wear and is neither livestock nor capital, and it has a keeping only if a cistern may hold it.

### Needs

A need is a named need that any of several goods can fill, each at an equivalence: bread grain, fat, drink, fuel, light. Ladders of wants ([M28](mechanisms.md#m28-ladder-of-wants)), rations and the fodder of livestock state amounts of a need, in thousandths of a unit of the need, and each member says how much of its good fills one unit. A need for bread grain whose unit is a kilogram of wheat has wheat as a member at 1000 and rye at 1050, if 1.05 kg of rye does the work of a kilogram of wheat. A need has:

- `id`;
- `members`: the goods that fill it, at least one, in the order of preference of every class without an order of its own. Each has:
    - `good`, given once in the need;
    - `quantity`: the amount of the good that fills one unit of the need, in thousandths of its unit or in items, at least 1;
    - `forbidden`: optional. The marks on which the good may not fill the need, each with a `mark` of the calendar, given once among the member's, and `statuses`, optional, the statuses ([M25](mechanisms.md#m25-status)) to which it is forbidden, each given once. Absent, it is forbidden to everyone.
- `preferences`: optional. Orders of preference for some classes, each with:
    - `classes`: at least one, each given once and in no earlier preference of the need;
    - `order`: every member's good, once each, most preferred first.

### Restrictions

A restriction reserves an act concerning goods, at a place, to a status, a class or the members of a body. Others are shut out, confined to a market, limited to selling wholesale to those it favours, or admitted for a fee. A restriction has:

- `id`;
- `when`: optional. A [condition](#conditions).
- `first_date` and `last_date`: optional. The first and last days on which the restriction is in force, both included, each a [date](#dates). Absent, it is in force from the start of a run and stays in force. With a condition as well, it is in force on the days between its dates on which the condition holds.
- `goods`: the goods it concerns, at least one, each given once.
- `act`: the act it reserves, one of `buy`; `hold`; `use`; `make`; `sell-retail`, selling at retail; `buy-to-resell`, buying to sell again; `carry`, carrying on a stretch of route; and `cross-gateway`, taking through a gateway.
- `place`: where it applies, an object whose `kind` is one of:
    - `jurisdiction`: the jurisdiction of each actor of a kind, `actor_kind` ([M35](mechanisms.md#m35-corporate-actor)), for any act;
    - `market`: markets of a form, `form` ([M17](mechanisms.md#m17-market)), for buying, selling at retail and buying to resell;
    - `leg`: legs of a kind, `leg_kind` ([M22](mechanisms.md#m22-route-leg)), for carrying;
    - `gateway`: the gateways of a kind, `gateway` ([Kinds of gateway](#kinds-of-gateway)), for crossing them.
- `favoured`: those to whom the act is reserved, at least one, each given once, each an object whose `kind` is one of `status`, with `status`; `class`, with `class`; and `members`, the members of a body of a kind of actor, with `actor_kind`.
- `others`: what others may do, an object whose `kind` is one of:
    - `shut-out`: nothing;
    - `market`: the act only at markets of a form, `form`, for buying, selling at retail and buying to resell;
    - `wholesale`: selling only wholesale, to those the restriction favours, for a restriction on selling at retail;
    - `fee`: the act for a fee, charged on each sale for buying, selling at retail and buying to resell, and on each shipment for carrying and crossing a gateway. Holding, using and making involve no sale or shipment, so a restriction on them has no fee. It has `fee`, which is `{"kind": "share", "share": ...}`, a share of the goods' value at the city's price, in thousandths, from 1 to 1000, or, for a shipment only, `{"kind": "load", "money": ...}`, a sum for each load, at least 1; and `payee`, the fund that receives it, with `actor_kind` and `fund`, a kind of fund ([M37](mechanisms.md#m37-fund)) of that kind of actor.
- `compliance`: optional, 1000 if absent. The share of others that comply, in thousandths, at most 1000.
- `leak_factor`: the factor on the price, in thousandths, at least 1 and above or below 1000, but not 1000, at which the demand of those who do not comply is met from ordinary supply. It is given if and only if the compliance is below 1000.
- `gifts_exempt`: optional, false if absent. Whether goods received as awards and gifts are exempt.
- `duty`: optional. The labour obligation ([M33](mechanisms.md#m33-labour-obligation)) that goes with the privilege.

Restrictions may overlap: several may be in force for the same act on the same good at the same place. An act must satisfy every one of them. Each restriction's `others` applies only to those it does not favour, so one who is favoured by one restriction and not by another is bound by the other's alone. Of what the restrictions that do not favour someone let them do, the strictest governs, in the order shut out, confined to a market, limited to selling wholesale, and admitted for a fee, so that a restriction that shuts them out prevails over one that admits them for a fee. Confinements to markets intersect: the act is allowed only at a form of market that every confining restriction names, and where no form is named by all of them, the outsider is shut out. Where every one admits them for a fee, the fees are added. Each restriction's leak acts on its own: the demand of those who do not comply with it is met at its own leak factor.

### Checks

Loading checks the section in this order, and reports the first failure, naming the field:

- The goods: there are at most 100, flow goods included.
- Each good: it has a mass, of at least 1, if and only if it can be carried, and at least 1000 if it is measured in kilograms; its keeping and wear are losses whose share is from 1 to 1000 and whose days are at least 1; a flow good has a keeping only if a cistern may hold it, and has no wear, livestock or capital; livestock is counted, its fodder is a declared need and its fodder a day is at least 1; each measure holds at least 1; and the rows of a flow good's fee, under every value, give no class or need twice, name declared needs of which the good is a member, have prices that check, have a row that matches every user only at the end, and have no row that matches only users an earlier one also matches.
- Each need: it has a member; each member is a declared good, not given twice, with a quantity of at least 1, forbidden on marks of the calendar, each given once, to statuses each given once; each preference names a class, gives none twice and none that an earlier preference gives, and orders every member once and nothing else.
- Each restriction: its condition; its first and last dates are days of the calendar, both of the declared year or neither, and the last is not before the first; it concerns a good, gives none twice, and each is declared; its place suits its act; it favours someone, and no one twice; what others may do suits its act: a fee only for an act charged on a sale or a shipment, a fee for a load only on a shipment, a fee's share from 1 to 1000 and a fee for a load at least 1; the compliance is at most 1000; and a leak factor of at least 1, other than 1000, is given if and only if the compliance is below 1000.

Every switched value and condition is checked as [above](#values-that-depend-on-a-switch), and a price as under [Prices](#prices). The classes and statuses that the section names, in the fees of flow goods under every value, the members and preferences of needs, and those restrictions favour, are declared in [`society.json`](#society) and resolved by the pass described under [References between sections](#references-between-sections). The forms of market, kinds of leg and kinds of gateway that restrictions name are declared in [`markets.json`](#markets-stocks-and-carriage) and resolved by the same pass, which also refuses a form that does not sell every good of its restriction. The labour obligations that go with restrictions' privileges are declared in [`work.json`](#labour-obligations) and resolved by the same pass. The kinds of actor that restrictions name, in whose jurisdiction they apply, whose members they favour, each of which is a body, and whose funds receive their fees, are declared in [`actors.json`](#corporate-actors) and resolved by the same pass, and so are those funds, each a fund of its kind of actor.

## Production

`production.json` holds the production of the section of goods and production:

- `recipes`: the recipes ([M13](mechanisms.md#m13-recipe)).
- `cuts`: optional. The cuts, each limiting under a switch an input of some recipes ([M13](mechanisms.md#m13-recipe)).
- `crops`: optional. The crops, the field form of a recipe ([M13](mechanisms.md#m13-recipe)).
- `herds`: optional. The herds, the herd form of a recipe ([M13](mechanisms.md#m13-recipe)).
- `harvest_variation`: optional. The rule that draws the harvest factor, with its weather regions and crop groups ([M15](mechanisms.md#m15-harvest-variation)). A ruleset with crops has it, since every crop belongs to one of its groups.
- `land_use`: optional. The kinds of land, the grades of land, the conversions between kinds and the plan rule ([M14](mechanisms.md#m14-land-use)). A ruleset with crops or herds has it, since every crop and herd is kept on land of one of its kinds.
- `common_rights`: optional. The common rights, each over land of a kind ([M16](mechanisms.md#m16-common-right)).

Loading checks the section after goods, in the order of the list above. Its recipes, crops, herds, conversions and common rights name the goods of `goods.json` and marks of the calendar, its crops' dates are date expressions of the calendar, and its conditions and cuts name switches. The code is in `crates/tenure-core/src/ruleset/production.rs`, with land use and common rights in `production/land.rs`.

```json
{
  "recipes": [
    {
      "id": "mill-wheat",
      "venue": { "kind": "establishment", "establishment_kind": "water-mill" },
      "custom": true,
      "inputs": [{ "good": "wheat", "quantity": 100000 }],
      "labour": [{ "occupation": "miller", "minutes": 60 }],
      "outputs": [{ "good": "flour", "quantity": 80000 }, { "good": "bran", "quantity": 18000 }]
    },
    {
      "id": "grind-at-home",
      "venue": { "kind": "household" },
      "inputs": [{ "good": "wheat", "quantity": 1000 }],
      "capital": [{ "good": "quern", "quantity": 1, "hire": { "money": 1, "per": 2 } }],
      "labour": [{ "groups": ["woman"], "minutes": 12 }],
      "outputs": [{ "good": "flour", "quantity": 850 }]
    },
    {
      "id": "brew-sake",
      "venue": { "kind": "establishment", "establishment_kind": "brewery" },
      "inputs": [{ "good": "rice", "quantity": 100000 }],
      "labour": [{ "occupation": "brewer", "minutes": 600 }],
      "outputs": [{ "good": "sake", "quantity": 150000 }],
      "season": "winter"
    },
    {
      "id": "brew-shochu",
      "venue": { "kind": "establishment", "establishment_kind": "brewery" },
      "inputs": [{ "good": "rice", "quantity": 100000 }],
      "labour": [{ "occupation": "brewer", "minutes": 900 }],
      "outputs": [{ "good": "shochu", "quantity": 40000 }],
      "season": "winter"
    },
    {
      "id": "quarry-stone",
      "venue": { "kind": "site", "site_kind": "quarry", "capacity": 40 },
      "labour": [{ "occupation": "quarryman", "minutes": 480 }],
      "outputs": [{ "good": "stone", "quantity": 1000 }]
    },
    {
      "id": "night-soil",
      "venue": { "kind": "household" },
      "per_head": true,
      "outputs": [{ "good": "night-soil", "quantity": 1200 }]
    }
  ],
  "cuts": [
    {
      "id": "brewing-in-dearth",
      "when": { "switch": "dearth", "values": ["short", "famine"] },
      "recipes": ["brew-sake", "brew-shochu"],
      "good": "rice",
      "quantity": { "switch": "dearth", "values": { "short": 2000000 }, "default": 0 }
    }
  ],
  "crops": [
    {
      "id": "wheat",
      "land_kind": "arable",
      "group": "grain",
      "seed": { "good": "wheat", "quantity": 180000 },
      "outputs": [{ "good": "wheat", "quantity": 720000 }, { "good": "straw", "quantity": 1200000 }],
      "grades": [{ "grade": "good", "factor": 1250 }, { "grade": "poor", "factor": 700 }],
      "sowing": {
        "kind": "range",
        "from": { "kind": "date", "reckoning": "julian", "month": 10, "day": 1 },
        "to": { "kind": "date", "reckoning": "julian", "month": 11, "day": 11 }
      },
      "harvest": {
        "kind": "range",
        "from": { "kind": "date", "reckoning": "julian", "month": 7, "day": 25 },
        "to": { "kind": "date", "reckoning": "julian", "month": 8, "day": 24 }
      },
      "tasks": [
        {
          "id": "plough",
          "dates": { "kind": "mark", "mark": "ploughing" },
          "labour": [{ "groups": ["man"], "minutes": 1800 }],
          "capital": [{ "good": "ox", "quantity": 2, "hectares": 12, "hire": { "money": 2 } }]
        },
        {
          "id": "reap",
          "dates": {
            "kind": "range",
            "from": { "kind": "anchor", "anchor": { "harvest-start": "wheat" } },
            "to": { "kind": "anchor", "anchor": { "harvest-end": "wheat" } }
          },
          "labour": [{ "groups": ["man"], "minutes": 3000 }, { "groups": ["man", "woman"], "minutes": 1200 }]
        }
      ],
      "inputs": [{ "good": "dung", "levels": [{ "quantity": 5000000, "factor": 1150 }, { "quantity": 10000000, "factor": 1250 }] }]
    },
    {
      "id": "rice",
      "land_kind": "paddy",
      "group": "rice",
      "seed": { "good": "rice", "quantity": 60000 },
      "outputs": [{ "good": "rice", "quantity": 2000000 }, { "good": "straw", "quantity": 2500000 }],
      "sowing": { "kind": "mark", "mark": "planting" },
      "harvest": { "kind": "mark", "mark": "rice-harvest" },
      "tasks": [{ "id": "transplant", "dates": { "kind": "mark", "mark": "planting" }, "labour": [{ "groups": ["woman"], "minutes": 12000 }] }],
      "water": { "seasons": [{ "mark": "growing", "per_day": 60000 }], "loss": 900 }
    },
    {
      "id": "vines",
      "land_kind": "vineyard",
      "group": "wine",
      "outputs": [{ "good": "wine", "quantity": 1800000 }],
      "harvest": { "kind": "mark", "mark": "vintage" },
      "tasks": [{ "id": "prune", "dates": { "kind": "mark", "mark": "winter" }, "labour": [{ "groups": ["man"], "minutes": 6000 }] }],
      "years_to_bearing": 4
    }
  ],
  "herds": [
    {
      "id": "sheepfold",
      "land_kind": "pasture",
      "livestock": "sheep",
      "stocking": { "head": 4, "hectares": 1 },
      "outputs": [{ "good": "wool", "quantity": 12000 }, { "good": "sheep", "quantity": 7 }],
      "labour": [{ "groups": ["boy"], "minutes": 18000 }],
      "per": 10,
      "grazing": "grazing"
    }
  ],
  "harvest_variation": {
    "regions": [{ "id": "plain" }, { "id": "delta" }],
    "groups": [
      { "id": "grain", "variation": 220, "floor": 200, "persistence": 150 },
      { "id": "rice", "variation": 150, "floor": 300 },
      { "id": "wine", "variation": 400, "floor": 50 }
    ],
    "distance": [{ "km": 50, "correlation": 700 }, { "km": 200, "correlation": 400 }],
    "shared_source": 900,
    "between_regions": [{ "regions": ["plain", "delta"], "correlation": 100 }],
    "between_groups": [{ "groups": ["grain", "wine"], "correlation": 500 }],
    "events": [
      { "id": "late-frost", "chance": 60, "season": "spring", "land_kinds": ["vineyard"], "groups": ["wine"], "loss": 500 },
      { "id": "wet-harvest", "chance": 150, "season": "harvest-time", "groups": ["grain"], "loss": 0 }
    ],
    "sources": [{ "source": "river", "variation": 250, "floor": 300, "persistence": 300, "region": "delta", "correlation": 800 }],
    "known": 30
  },
  "land_use": {
    "kinds": [
      {
        "id": "arable",
        "courses": [{ "kind": "crop", "crop": "wheat", "share": 500 }, { "kind": "fallow", "share": 500 }],
        "rotate": true,
        "condition": { "fall": 100, "fallow": 100, "floor": 333, "crops": [{ "crop": "wheat", "least": 700 }] }
      },
      {
        "id": "paddy",
        "courses": [{ "kind": "crop", "crop": "rice", "share": 1000 }],
        "depends_on": { "kind": "work", "work_kind": "dyke", "reverts_to": "marsh" }
      },
      { "id": "vineyard", "courses": [{ "kind": "crop", "crop": "vines", "share": 1000 }] },
      { "id": "pasture", "courses": [{ "kind": "grazing", "share": 1000 }] },
      { "id": "hill", "site": { "site_kind": "quarry", "hectares": 50 } },
      { "id": "marsh" }
    ],
    "grades": [{ "id": "good" }, { "id": "poor" }],
    "conversions": [
      { "id": "plant-vines", "from": "arable", "to": "vineyard", "labour": [{ "groups": ["man"], "minutes": 30000 }], "years": 4 },
      { "id": "enclose", "from": "arable", "to": "pasture", "labour": [{ "groups": ["man"], "minutes": 6000 }], "holder_share": 750, "ends": ["fallow-grazing"] },
      { "id": "drain-marsh", "from": "marsh", "to": "paddy", "labour": [{ "groups": ["man"], "minutes": 60000 }], "years": 2, "work_kind": "dyke", "water": { "source": "river", "share": 5 } }
    ],
    "plan": { "kind": "responsive", "share": 100 }
  },
  "common_rights": [
    {
      "id": "fallow-grazing",
      "land_kind": "arable",
      "holders": { "kind": "households" },
      "season": "grazing",
      "takes": { "kind": "grazing", "livestock": "sheep", "head": 2, "hectares": 1 },
      "paid": true
    },
    {
      "id": "stone-getting",
      "land_kind": "hill",
      "holders": { "kind": "members", "actor_kind": "village" },
      "takes": { "kind": "good", "good": "stone", "quantity": 5000 },
      "due": { "price": { "money": 1, "per": 2 }, "payee": { "actor_kind": "lord", "fund": "demesne" } },
      "reserve": true
    }
  ]
}
```

### Recipes

A recipe turns inputs into outputs in one step of work, a batch. The inputs are goods consumed, capital used without being consumed, and minutes of labour, and the outputs are one or more goods, by-products included. A recipe has:

- `id`;
- `when`: optional. A [condition](#conditions), under which the recipe may be worked.
- `venue`: where it is worked, an object whose `kind` is one of:
    - `establishment`: an establishment of a kind, `establishment_kind` ([M30](mechanisms.md#m30-occupation-and-posts));
    - `household`: a household, for work done at home;
    - `rural-unit`: a rural unit, for rural crafts;
    - `site`: a site of extraction of a kind, `site_kind`, such as a mine, quarry, salt pan, fishery or forest, where output needs only labour; and `capacity`, the most batches one site yields in a day, at least 1. Land of a kind whose `site` names the kind of site is one site for each so many hectares ([Kinds of land](#kinds-of-land)), and which other places are sites of a kind is a fact of the city document.
- `per_head`: optional, false if absent. Whether it is the per-head form: worked by a household for each of its members each day, with no input, capital or labour, which is how night soil arises. Its outputs are what each member makes each day.
- `custom`: optional, false if absent. Whether it is the custom form, in which an establishment works the recipe on a customer's goods and returns the outputs to the customer less a fee. The fee is a [levy on the use of a facility](#levies-on-events) that works the recipe ([M42](mechanisms.md#m42-levy)), which the section of levies declares.
- `inputs`: optional. The goods a batch consumes, each with a `good`, given once among the inputs, and a `quantity`, in thousandths of its unit or in items, at least 1. A flow good may be an input, taken on the day it is used.
- `capital`: optional. The goods a batch uses without consuming them, each with:
    - `good`: a good that can serve as capital ([M9](mechanisms.md#m9-good)), given once among the capital;
    - `quantity`: the amount a batch uses, at least 1;
    - `hire`: optional. A [price](#prices) for a day's use, at which an operator who lacks the good hires it from a household with some to spare. Absent, the good is not hired, and an operator without it does not work the recipe.

  The capital wears at the good's own rate of wear.
- `labour`: optional. The labour of a batch, each entry with exactly one of `occupation` ([M30](mechanisms.md#m30-occupation-and-posts)), given once among the entries, and `groups`, the [labour groups](#labour-groups) any of which can do the work, at least one and each given once; and `minutes`, at least 1. An hour of any group named counts the same, and the hours are drawn from the groups as [M32](mechanisms.md#m32-labour-budget) specifies. Two entries may share a group, but no two name the same groups, in whatever order. An establishment and a site state labour by occupation, and a household and a rural unit by labour group. Limits by status are stated once, on the statuses' open and closed [occupations](#statuses).
- `outputs`: optional. The goods a batch makes, each with a `good`, given once among the outputs, and a `quantity`, at least 1. A flow good may be an output only of an establishment, whose output of it is the day's capacity. A recipe without outputs makes only money, and is the recipe of a [mint](#mints).
- `season`: optional. The mark ([M1](mechanisms.md#m1-calendar)) whose days are the season in which it is worked. Absent, it is worked all year.

No field of a recipe depends on a switch. What changes under a switch is whether the recipe may be worked, by its condition, and how much of an input one venue may use, by a cut.

### Cuts

A cut limits how much of an input one venue may use in a year in some recipes together while a switch has some values, as a decree that cuts brewing in a short year does. A cut has:

- `id`;
- `when`: a [condition](#conditions), under which the cut is in force. A cut always has one.
- `recipes`: the recipes it limits, at least one, each given once. A cut names every recipe that uses the input for the same end, such as every kind of brewing from rice, so that a venue working several of them cannot escape the limit by moving the input from one to another.
- `good`: the input it limits, an input of every one of the recipes.
- `quantity`: the most of the good that one venue may use in all of the recipes together in a year, in thousandths of its unit or in items, at least 0, so that 0 stops them. A switched value.

Where several cuts in force limit the same good at a venue, the venue keeps within each of them, so that where their recipes overlap the smallest limit binds. Cuts on the same good may name the same recipes and hold under the same values of a switch.

A cut is the same quantity for every venue. A cut to a share of each venue's licensed quantity, such as a brewer's licence for a stated quantity of rice, needs licences, which are not yet part of the format.

### Crops

A crop is the field form of a recipe: so much seed and labour for a hectare of a kind of land, and so much product in a mean year, arriving at the harvest. It is worked on a rural unit's or a field parcel's land for the occupier ([M13](mechanisms.md#m13-recipe)). The year's harvest is the mean times the harvest factor of the crop's group ([M15](mechanisms.md#m15-harvest-variation)), the multiplier for the land's grade, and the factors for the water and inputs the crop received, for the labour done within each task's dates and for the land's condition ([M14](mechanisms.md#m14-land-use)). Crops are declared apart from recipes, so a crop is never a recipe: a mint cannot strike with one, and what names a crop, such as a harvest anchor or a trigger on the harvest, names only a crop. A crop has:

- `id`;
- `when`: optional. A [condition](#conditions), under which the crop may be grown.
- `land_kind`: the kind of land it is grown on, declared in [`land_use`](#land-use), a course of which grows it as its crop or its second crop.
- `group`: its crop group, declared in `harvest_variation`, whose harvest factor it takes.
- `seed`: optional. The seed sown on a hectare: a `good` and a `quantity`, in thousandths of its unit or in items, at least 1. Absent, nothing is sown, as for a crop grown from its roots. A tree crop has none.
- `outputs`: the product of a hectare in a mean year, gross of seed, at least one, each with a `good`, given once among the outputs, in the form it is stored in, and a `quantity`, at least 1. By-products such as straw, fibre and fuel are outputs.
- `grades`: optional. The multipliers on the outputs for the grades of land, each with a `grade`, declared in [`land_use`](#land-use) and given once among the crop's, and a `factor` in thousandths, at least 1. The grade of each rural unit's and parcel's land is a fact of the city document; a grade the crop does not list has a multiplier of 1000.
- `sowing`: the days on which it is sown, a [date expression](#date-expressions). A tree crop has none, and every other crop has one.
- `harvest`: the days of its harvest, a date expression. Its first and last days are the crop's `harvest-start` and `harvest-end` [anchors](#anchors).
- `tasks`: the work of a hectare, at least one task, each with:
    - `id`, unique among the crop's tasks;
    - `dates`: the days within which it is done, a date expression;
    - `labour`: the labour for a hectare, at least one entry, each with `groups` and `minutes`, as a household's [recipe](#recipes) states them;
    - `capital`: optional. The capital it uses, each with a `good` that can serve as capital ([M9](mechanisms.md#m9-good)), given once among the capital; a `quantity`, at least 1; the `hectares`, at least 1, that the quantity works within the task's dates, so that a plough team of two oxen to twelve hectares is a quantity of 2 and 12 hectares; and `hire`, optional, a [price](#prices) for a day's use, at which an occupier who lacks the good hires it from a household with some to spare. Absent, the good is not hired, and an occupier without it does not do the task.

  Where labour within a task's dates is short, the area carried through the task is cut in proportion.
- `water`: optional. On irrigated land, the water the crop needs ([M56](mechanisms.md#m56-water-network)):
    - `seasons`: at least one, each with a `mark` whose days are the season, given once among the seasons, and `per_day`, the water a hectare needs on each of its days in litres, at least 1;
    - `loss`: the share of the yield lost if none of the water is received, in thousandths, from 1 to 1000. A crop that receives part of its water loses the same part of the share.
- `inputs`: optional. Inputs that raise the yield, such as manure, night soil and bought fertiliser, each with a `good`, given once among the inputs and not a flow good, and `levels`, at least one, in ascending order of quantity, each with the `quantity` put on a hectare, at least 1, and the `factor` on the yield it brings, in thousandths, at least 1. The inputs are taken from the occupier's stock at sowing.
- `years_to_bearing`: optional. For a tree crop, such as vines, an orchard or palms, the years from planting to its first harvest, at least 1. A tree crop is planted once, by a [conversion](#conversions-of-land) to its kind of land, and is not sown each year: some conversion to the kind gives at least as many years before the land bears.
- `second_crop`: optional, false if absent. Whether it can be a second crop, sown on part of a [course](#kinds-of-land) after its crop is harvested in the same year. A tree crop cannot.

The dates of a crop and of its tasks are each a single day or a range: a date, an anchor, an offset or a range, or a mark whose expression is one of these. They may name the harvest anchors of any crop in the section, including the crop's own, so that reaping can fall within the harvest. They may not name a mark that has a condition or kinds of settlement, nor a mark dated through other marks by one that has, since the crop would then have no dates under the switch's other values or in other kinds of settlement, and nor would any day counted from its harvest. A crop that differs from one value of a switch to another is declared once for each value, each with a condition. A crop whose dates name another crop's harvest relies on that crop's dates, which are checked in the same way. A slot is neither a single day nor a range, so a crop's dates never name one, with or without a default, and every day they have falls in every settlement. A crop's `harvest` may not depend on itself, through the harvests of other crops or through marks of the calendar: that loop is refused by the final pass described under [References between sections](#references-between-sections).

No field of a crop depends on a switch. What changes under a switch is whether the crop may be grown, by its condition.

### Herds

A herd is the herd form of a recipe: livestock kept on grazed land of a kind, as capital that yields each year ([M13](mechanisms.md#m13-recipe)). A head's fodder when there is no grazing is its livestock's fodder ([M9](mechanisms.md#m9-good)). A herd has:

- `id`;
- `when`: optional. A [condition](#conditions), under which the herd may be kept.
- `land_kind`: the kind of land it is kept on, declared in [`land_use`](#land-use), which has a course of grazing.
- `livestock`: the good it is made of, which is livestock.
- `stocking`: the `head`, at least 1, that so many `hectares`, at least 1, carry.
- `outputs`: the output of `per` head in a year, such as wool, young and milk, at least one, each with a `good`, given once among the outputs and not a flow good, and a `quantity`, at least 1. Young are an output of the livestock itself.
- `labour`: optional. The labour of `per` head in a year, each entry with `groups` and `minutes`, as a household's [recipe](#recipes) states them.
- `per`: optional, 1 if absent. The number of head whose output and labour are given, at least 1, so that seven lambs from ten ewes is a quantity of 7 for 10 head.
- `grazing`: optional. The mark whose days are the season of grazing, outside which each head eats its livestock's fodder. Absent, the herd grazes all year.

No field of a herd depends on a switch.

### Harvest variation

`harvest_variation` is the rule that draws the harvest factor, a multiplier on a crop's mean yield, for each year, weather region, rural unit and crop group ([M15](mechanisms.md#m15-harvest-variation)). Drawing it is the simulation's work; the ruleset gives:

- `regions`: the weather regions, at least one, each an object with an `id`. Which region each rural unit and field district belongs to is a fact of the city document, not of the ruleset; an outside market gives its own ([Outside markets](#outside-markets)).
- `groups`: the crop groups, at least one, each with:
    - `id`;
    - `variation`: the coefficient of variation of the factor, in thousandths, at most 1000;
    - `floor`: the least factor, in thousandths of the mean, below 1000;
    - `persistence`: optional, 0 if absent. The correlation of one year's factor with the year before's, in thousandths, below 1000, which makes bad years come in runs.
- `distance`: optional. The correlation of two rural units of one region by the distance between them: bands, each with `km`, a distance in kilometres, at least 1, ascending from band to band, and the `correlation` of two units no farther apart than it and farther apart than the band before, in thousandths, at most 1000. Units farther apart than the last band take its correlation. Absent, the units of a region share one factor.
- `shared_source`: optional. The least correlation, in thousandths, at most 1000, of two rural units watered by one source ([M56](mechanisms.md#m56-water-network)), whatever the distance between them. Absent, a shared source adds nothing.
- `between_regions`: optional. Correlations between regions, each with `regions`, two different declared regions, a pair given once in either order, and a `correlation` in thousandths, at most 1000. Two regions not given are uncorrelated, which is what makes imports from a distant region an insurance.
- `between_groups`: optional. Correlations between crop groups in one place, each with `groups`, two different declared groups, a pair given once in either order, and a `correlation`, at most 1000. Two groups not given are uncorrelated.
- `events`: optional. Weather events, such as frost, drought and insects, each with:
    - `id`, by which a disease ([M61](mechanisms.md#m61-disease)) may read that the event marked a harvest;
    - `chance`: the chance in a year that it strikes a region, in thousandths, from 1 to 1000;
    - `season`: the mark whose days are the season in which it strikes the standing crops;
    - `regions`, `land_kinds` and `groups`: optional. The regions, kinds of land, declared in [`land_use`](#land-use), and crop groups it strikes, each given once. Absent, it strikes every one;
    - `loss`: the share of the harvest lost, in thousandths, at most 1000. At 0 the event only marks the harvest for a disease to read, as a wet harvest does.

  A flood or the failure of a work is a hazard ([M58](mechanisms.md#m58-hazard)), drawn there and not here.
- `sources`: optional. Yearly factors on the capacity of water sources ([M56](mechanisms.md#m56-water-network)), so that in a low year the outlets served last go short first, each with:
    - `source`: the water source, a [kind of water](#water-networks) that is a source, given once among the sources;
    - `variation`, `floor` and `persistence`: as for a crop group;
    - `region`: the region whose weather feeds the source;
    - `correlation`: the correlation of the source's factor with the region's harvest, in thousandths, at most 1000.
- `known`: optional, 0 if absent. The days before a crop's harvest begins on which the year's factor becomes known, at most 365, so that stockholders and levies can act on a short harvest before it is gathered.

Correlations are from 0 to 1000: the ruleset gives no negative correlation. The years whose factors a scenario fixes, as a scenario that replays a known famine does, are parameters of the scenario, not of the ruleset. Harvest variation takes no switched values and has no condition.

### Land use

`land_use` declares the kinds of land in which rural units and field parcels hold their land, the grades of land, the conversions that move land from one kind to another, and the rule by which holders share each kind's area among its courses ([M14](mechanisms.md#m14-land-use)). The areas of land by kind and holder are facts of the city document ([upper-layers.md](upper-layers.md#rural-units)), and run state once a run changes them. It has:

- `kinds`: the [kinds of land](#kinds-of-land), at least one.
- `grades`: optional. The grades of land, each an object with an `id`. The grade of each rural unit's and parcel's land is a fact of the city document, and a crop's yield is multiplied by it ([Crops](#crops)).
- `conversions`: optional. The [conversions](#conversions-of-land).
- `plan`: optional, fixed if absent. The rule by which holders share each kind's area among its courses each year, an object whose `kind` is one of:
    - `fixed`: each year the courses take the shares the kind gives them;
    - `responsive`: each year a holder moves up to `share` of its area of a kind, in thousandths from 1 to 1000, from its courses toward those with the higher net return at the last year's prices, measured by the hectare where land is short and by the day of labour where labour is short. The shares the kind gives are where its area starts.

#### Kinds of land

A kind of land is cropped or grazed by its courses, a site of extraction by its site, or neither, when it is closed to all use, as a reserve or a salt waste is. A kind has:

- `id`;
- `courses`: optional. The courses among which the kind's area is shared each year, each an object with a `share` of the area, in thousandths, at least 1, the shares coming to 1000, and a `kind` that is one of:
    - `crop`: a `crop`, grown on the kind, and optionally a `second_crop`, with a `crop` of the kind that can be a second crop and the `share` of the course's area that carries it after the course's crop is harvested, in thousandths from 1 to 1000. A tree crop is followed by no second crop.
    - `fallow`: land rested for the year, on which the land's condition recovers.
    - `grazing`: land in grass, on which the kind's [herds](#herds) are kept.

  While the condition of a course's crop does not hold, its share lies fallow. Absent, the land is neither cropped nor grazed.
- `rotate`: optional, false if absent. Whether the courses rotate over the land, so that each part of it passes through each course in turn, in the order given, as in a two- or three-field rotation. Only a kind with two or more courses rotates, and not one with a tree crop, which stands for years.
- `site`: optional. The site of extraction that the land is ([M13](mechanisms.md#m13-recipe)): `site_kind`, a kind of site at which some recipe is worked, and `hectares`, at least 1. Every `hectares` of the kind's land in a rural unit or district is one site of that kind, which yields each recipe worked at sites of the kind up to the recipe's capacity, and from which [common rights](#common-rights) take goods. Land that is a site may also have courses, as a wood that is grazed does.
- `depends_on`: optional. What the kind depends on, an object whose `kind` is `work`, with `work_kind`, a [kind of work](#kinds-of-work) that protects or drains the land, such as a dyke, or `water`, with `source`, a water source ([M56](mechanisms.md#m56-water-network)), a [kind of water](#water-networks) that is a source, that waters it, as irrigated land has; and `reverts_to`, the kind of land it becomes when the work has failed or the land receives none of its water. Kinds do not revert to one another in a cycle; a cycle is reported at its first kind in the order the kinds are declared.
- `condition`: optional. For a kind with a crop among its courses, the land's condition: a number in thousandths, at most 1000, held for each rural unit's land of the kind, by which the yield of every crop on it is multiplied, as salt in irrigated soil lowers it. It has:
    - `fall`: the fall for each crop taken on land that was not fallow the year before, a second crop included, from 1 to 1000;
    - `fallow`: the recovery for each fallow year, at most 1000;
    - `flood`: optional, 0 if absent. The recovery for each flood ([M58](mechanisms.md#m58-hazard)), at most 1000;
    - `floor`: the least condition, below 1000;
    - `crops`: optional. The conditions below which crops of the kind cannot be grown, so that wheat can fail before barley, each with a `crop` of the kind, given once, and `least`, the least condition at which it is grown, above the floor and at most 1000.

  Absent, cropping does not wear the land.

#### Conversions of land

A conversion moves land from one kind to another, as reclamation, drainage, enclosure and planting do. The area converted leaves one kind and joins the other, so that the unit's total is conserved, and the labour and materials come from the holder who converts ([M14](mechanisms.md#m14-land-use)). A conversion has:

- `id`;
- `when`: optional. A [condition](#conditions), under which the conversion may be made.
- `from` and `to`: the kind of land converted and the kind it becomes, two different kinds.
- `labour`: optional. The labour of converting a hectare, each entry with `groups` and `minutes`, as a household's [recipe](#recipes) states them.
- `materials`: optional. The goods consumed in converting a hectare, each with a `good`, given once among the materials and not a flow good, and a `quantity`, at least 1.
- `years`: optional. The years before the new land bears, at least 1. Absent, it bears the year after it is converted. A conversion that plants a tree crop gives at least the crop's years to bearing.
- `work_kind`: optional. The [kind of work](#kinds-of-work) without which the conversion cannot be made, such as the dyke that drains a marsh.
- `holder_share`: optional. The least share of the rural unit's cropped land, the land of its kinds with a crop among their courses, that the holder who converts must hold, in thousandths from 1 to 1000, as an enclosure that needs the holders of three quarters of the open fields does. Absent, any holder may convert.
- `ends`: optional. The [common rights](#common-rights) that the conversion ends, each given once and each a right on the land it converts.
- `water`: optional. The share of a water source ([M56](mechanisms.md#m56-water-network)) that the new land takes from the outlets below it: `source`, a [kind of water](#water-networks) that is a source, and `share`, in thousandths from 1 to 1000.

No field of land use depends on a switch. What changes under a switch is whether a crop may be grown and whether a conversion may be made, by their conditions.

### Common rights

A common right is the right of a set of households to take something from land of a kind that they do not hold ([M16](mechanisms.md#m16-common-right)): grazing, or a good such as fuel, timber, grass for manure, fish or fowl. It holds wherever land of its kind lies, in a rural unit or a district, and ends where a conversion that names it converts the land, or where the land's superior reserves land that the right lets it reserve. Reclamation by anyone of land that is open to all is a conversion that ends the right. A right has:

- `id`;
- `when`: optional. A [condition](#conditions), under which the right holds.
- `land_kind`: the kind of land it is exercised on, which is not closed to all use.
- `holders`: those who hold it, an object whose `kind` is one of `members`, the members of a body of a kind of actor, `actor_kind` ([M35](mechanisms.md#m35-corporate-actor)); `households`, the households of the rural unit or district where the land lies; and `everyone`.
- `season`: optional. The mark whose days are the season in which it holds. Absent, it holds all year.
- `takes`: what may be taken, an object whose `kind` is one of:
    - `grazing`: grazing by the stint, `head` of `livestock`, a good that is livestock and that some [herd](#herds) keeps, for each `hectares` of a holding, each at least 1. Grazing by right adds to the head a holder's herd may carry, and moves nothing. Only land with courses is grazed: its courses of grazing and fallow, and its crops' courses on the stubble after the harvest, as common of shack was.
    - `good`: a `quantity` of a `good` for each household in a year, at least 1. The good is not a flow good, and is an output of a recipe worked at the land's kind of site, which the household works for its own hours at the land's capacity as a site of extraction.
- `due`: optional. What is paid for what is taken: `price`, a [price](#prices) for each head grazed in the season or for each unit of the good taken, and `payee`, the fund that receives it, with `actor_kind` and `fund`, a kind of fund ([M37](mechanisms.md#m37-fund)) of that kind of actor. Absent, it is taken free.
- `reserve`: optional, false if absent. Whether the land's superior may reserve it, which ends the right.
- `paid`: optional, false if absent. Whether those who lose the right, by a conversion or a reserve, are paid for it.

No field of a common right depends on a switch.

### Checks

Loading checks the section in this order, and reports the first failure, naming the field:

- Each recipe: its condition; a site's capacity is at least 1; a recipe of the per-head form is worked by a household, is not of the custom form, has no input, capital or labour, and has an output; a recipe of the custom form is worked by an establishment and has an input; a site's recipe has no input; each input is a declared good, given once, in a quantity of at least 1; each good of the capital is a declared good that can serve as capital, given once, in a quantity of at least 1, with a hire that checks; each entry of the labour has either an occupation, given once, or labour groups, as its venue requires, the groups each given once and not the same as another entry's, with at least 1 minute; a recipe that is not of the per-head form has an input or labour; each output is a declared good, given once, in a quantity of at least 1, and a flow good only at an establishment; and its season is a mark of the calendar.
- Each cut: its condition; it limits a recipe, gives none twice, and each is declared; its good is an input of every one of its recipes; and its quantity is at least 0 under every value.
- Each crop: its condition; its kind of land is declared, and one of its courses grows the crop; its group is a crop group of `harvest_variation`; its seed, which a tree crop does not have, is a declared good that is not a flow good, in a quantity of at least 1; it has an output, and each output is a declared good that is not a flow good, given once, in a quantity of at least 1; each grade is declared and given once, with a multiplier of at least 1; a tree crop has no sowing and every other crop has one; its sowing, its harvest and the dates of its tasks are date expressions that check, each a single day or a range, whose harvest anchors name crops of the section and whose marks, and the marks they are dated by, have no condition and no kinds of settlement; it has a task, each task has labour, each entry of which names at least one labour group, each once and not the same groups as another entry, with at least 1 minute, and each good of its capital is a declared good that can serve as capital, given once, in a quantity of at least 1, for at least 1 hectare, with a hire that checks; its water has a season, each a mark of the calendar given once with at least 1 litre a day, and a loss from 1 to 1000; each input is a declared good that is not a flow good, given once, with a level, the levels ascending in quantity from at least 1, each with a multiplier of at least 1; its years to bearing are at least 1, and a conversion to its kind of land gives at least as many years before the land bears; and a tree crop is not a second crop.
- Each herd: its condition; its kind of land is declared and has a course of grazing; its livestock is a declared good that is livestock; its stocking's head and hectares are each at least 1; it has an output, and each output is a declared good that is not a flow good, given once, in a quantity of at least 1; each entry of its labour names at least one labour group, each once and not the same groups as another entry, with at least 1 minute; its `per` is at least 1; and its grazing is a mark of the calendar.
- Harvest variation: it has a region and a crop group; each group's coefficient of variation is at most 1000, and its floor and persistence below 1000; the distances ascend from at least 1 km, and every correlation is at most 1000; each correlation between regions or groups names two different declared ones, a pair not given before in either order; each event's chance is from 1 to 1000, its season is a mark of the calendar, its regions, kinds of land and groups are declared, it gives no region, kind of land or group twice, and its loss is at most 1000; each source is given once, its variation, floor and persistence are as a group's, and its region is declared; and the days before a harvest on which the factor is known are at most 365.
- Land use: it has a kind of land. Each kind: each course has a share of at least 1; a course's crop is declared and grown on the kind, and a course with a second crop has a crop that is not a tree crop and a second crop that is declared, grown on the kind and can be a second crop, with a share from 1 to 1000; the shares of the courses come to 1000; a kind that rotates has two or more courses and no tree crop; its site's kind is a kind of site at which a recipe is worked, and its hectares are at least 1; the kind it reverts to is declared, and the kind is not the first, in the order of declaration, of kinds that revert to one another in a cycle; and its condition belongs to a kind with a crop among its courses, its fall is from 1 to 1000, its recoveries are at most 1000, its floor is below 1000, and each crop it bars is declared, grown on the kind and given once, at a condition above the floor and at most 1000. Each conversion: its condition; its kinds of land are declared and differ; each entry of its labour names at least one labour group, each once and not the same groups as another entry, with at least 1 minute; each material is a declared good that is not a flow good, given once, in a quantity of at least 1; its years are at least 1; its holder's share is from 1 to 1000; the rights it ends are given once, declared, and rights on the land it converts; and its share of a water source is from 1 to 1000. A responsive plan's share is from 1 to 1000.
- Each common right: its condition; its kind of land is declared and is not closed to all use; its season is a mark of the calendar; grazing is on land with courses, and names a declared good that is livestock and that a herd keeps, with head and hectares of at least 1; a good taken is declared, is not a flow good, and is an output of a recipe worked at the kind of site that the land is, in a quantity of at least 1; and its due has a price that checks.

Every switched value and condition is checked as [above](#values-that-depend-on-a-switch), and a price as under [Prices](#prices). A recipe without outputs is checked by the final pass described under [References between sections](#references-between-sections), which refuses it unless a mint strikes money with it, and the same pass refuses a crop whose harvest is dated by its own harvest. The kinds of establishment, occupations and labour groups that the section names are declared in [`work.json`](#work) and resolved by the same pass. The kinds of actor whose members hold common rights, each of which is a body, and whose funds receive their dues, and those funds, are declared in [`actors.json`](#corporate-actors) and resolved by the same pass. Each recipe of the custom form needs a [levy on the use of a facility](#levies-on-events) that works it, which is its fee, in [`levies.json`](#levies-and-transfers), and the same pass refuses one without. The kinds of work that kinds of land depend on and that conversions of land need are resolved against [`settlements.json`](#settlements-and-works) by the same pass. The water sources ([M56](mechanisms.md#m56-water-network)) are declared by a part of that section not yet part of the format, so they are held as identifiers. A kind of site is the kind that recipes are worked at; land of a kind with a site is a site of that kind, and the city document names the other places that are sites of a kind.

## Markets, stocks and carriage

`markets.json` holds the section of markets, stocks and carriage:

- `groups`: the groups of goods, at most 8. A household is assigned one market for each group ([M17](mechanisms.md#m17-market)).
- `forms`: optional. The forms of market ([M17](mechanisms.md#m17-market)).
- `market_rule`: the parameters of the market rule ([M18](mechanisms.md#m18-price-rule)) that every good priced by it shares, unless its own rule gives others.
- `prices`: optional. The price rule of each good ([M18](mechanisms.md#m18-price-rule)).
- `stockholding`: optional. The stockholding rules ([M19](mechanisms.md#m19-stockholding-rule)).
- `stores`: optional. The kinds of store ([M20](mechanisms.md#m20-store)).
- `carriage`: optional. The walking speed and the modes of carriage ([M21](mechanisms.md#m21-carriage-mode)).
- `legs`: optional. The kinds of route leg ([M22](mechanisms.md#m22-route-leg)).
- `gateways`: optional. The kinds of gateway ([M23](mechanisms.md#m23-gateway-and-outside-market)).
- `outside_markets`: optional. The outside markets ([M23](mechanisms.md#m23-gateway-and-outside-market)).
- `consignments`: optional. The consignments ([M24](mechanisms.md#m24-consignment)).

Loading checks the section after the section of production, in the order of the list above, and then checks the stockholding rules again against the outside markets and consignments, which are declared after them. Its forms' days are marks of the calendar, a form's settlement names goods and rate tables of `money.json` and switches, its prices name goods, and the recipes and crops of `production.json`, its bounds' conditions name switches, its stockholding rules name goods, needs, switches, and the crops of `production.json`, its modes of carriage name goods and switches, its kinds of leg name marks of the calendar, its kinds of gateway name modes of carriage, goods, switches and marks of the calendar, its outside markets name goods, marks of the calendar, and the weather regions and crop groups of `production.json`, and its consignments name goods, switches, marks of the calendar, kinds of store, kinds of gateway, outside markets and modes of carriage. The code is in `crates/tenure-core/src/ruleset/markets.rs`, that of stockholding in `markets/stock.rs`, that of stores in `markets/store.rs`, that of carriage and kinds of leg in `markets/carriage.rs`, that of kinds of gateway and outside markets in `markets/gateway.rs`, and that of consignments in `markets/consignment.rs`.

```json
{
  "groups": [
    { "id": "grain", "goods": ["wheat", "rye", "flour"] },
    { "id": "victuals", "goods": ["bread", "ale", "herring"] },
    { "id": "wares", "goods": ["salt", "silver"] }
  ],
  "forms": [
    {
      "id": "market-place",
      "days": "market-day",
      "places": ["market-hall", "market-place"],
      "groups": ["grain", "victuals"],
      "sale_only": { "actor_kind": "commune", "goods": ["wheat", "rye"] }
    },
    { "id": "shop", "groups": ["victuals", "wares"] }
  ],
  "market_rule": { "damping": 100, "step": 50, "carry_over": 60, "days": 30 },
  "prices": [
    {
      "good": "wheat",
      "reference": { "money": 1, "per": 4 },
      "bounds": [
        {
          "when": { "switch": "dearth", "values": ["declared"] },
          "bound": "ceiling",
          "limit": { "kind": "multiple", "factor": 2000 },
          "actor_kind": "commune"
        }
      ]
    },
    { "good": "rye", "reference": { "money": 1, "per": 5 } },
    { "good": "flour", "reference": { "money": 1, "per": 3 }, "rule": { "kind": "derived", "recipe": "mill-wheat" } },
    {
      "good": "bread",
      "reference": { "money": 2, "per": 5 },
      "rule": { "kind": "derived", "recipe": "bake", "allowances": [{ "good": "flour", "price": { "money": 1, "per": 20 } }] }
    },
    { "good": "ale", "reference": { "money": 1, "per": 10 } },
    { "good": "herring", "reference": { "money": 1, "per": 8 }, "rule": { "kind": "market", "days": 14 } },
    { "good": "salt", "reference": 2, "rule": { "kind": "posted" } }
  ],
  "stockholding": {
    "response": 1000,
    "rules": [
      {
        "id": "household-grain",
        "owner": { "kind": "class", "class": "smallholder" },
        "need": "bread-grain",
        "keep": { "consumption": true, "seed": true, "reserve": { "kind": "days", "days": 30 } },
        "recourse": true
      },
      {
        "id": "corn-merchant",
        "owner": { "kind": "establishment", "establishment_kind": "corn-chandler" },
        "good": "wheat",
        "buy": [{ "kind": "after-harvest" }, { "kind": "gateway" }],
        "release": { "kind": "paced", "multiplier": { "switch": "dearth", "values": { "declared": 2000 }, "default": 1000 } }
      },
      {
        "id": "town-granary",
        "owner": { "kind": "fund", "actor_kind": "commune", "fund": "granary" },
        "good": "wheat",
        "keep": { "reserve": { "kind": "share", "share": 250 }, "turnover": 333 },
        "buy": [{ "kind": "public", "price": { "kind": "market", "factor": 1050 }, "limit": 200000000 }],
        "release": { "kind": "public", "threshold": { "kind": "multiple", "factor": 1500 }, "price": { "kind": "multiple", "factor": 1250 } },
        "channel": { "switch": "dearth", "values": { "declared": { "kind": "distribution", "distribution": "dole" } }, "default": { "kind": "consignment", "consignment": "granary-to-rouen" } }
      }
    ]
  },
  "stores": [
    {
      "id": "granary",
      "attached": [{ "kind": "building" }, { "kind": "depot" }],
      "losses": [{ "group": "grain", "share": 30, "days": 365 }],
      "capacity": 300000,
      "custody": { "rent": { "kind": "share", "share": 20, "days": 365 }, "liable": true },
      "fireproof": true
    },
    { "id": "cottage-loft", "attached": [{ "kind": "dwelling", "classes": ["smallholder"] }, { "kind": "rural-unit" }], "capacity": 1500 }
  ],
  "carriage": {
    "walking_speed": 5000,
    "modes": [
      {
        "id": "ox-cart",
        "legs": ["road"],
        "forbidden": [{ "actor_kind": "commune", "hours": "dark" }],
        "load": { "kind": "goods", "kilograms": 500 },
        "capital": [{ "good": "ox", "quantity": 2 }],
        "crew": [{ "occupation": "carter", "persons": 1 }],
        "speed": 20,
        "tariff": { "money": 1, "per": 4 },
        "loss": { "kind": "distance", "share": 2 },
        "handling": { "minutes": 60, "charge": { "money": 1, "per": 2 } }
      },
      {
        "id": "barge",
        "legs": ["river"],
        "load": { "kind": "goods", "kilograms": 10000 },
        "crew": [{ "occupation": "boatman", "persons": 2 }],
        "speed": 25,
        "tariff": { "money": 1, "per": 20 },
        "upstream": { "speed": 10, "tariff": { "money": 1, "per": 8 } },
        "downstream": { "speed": 40 },
        "loss": { "kind": "voyage", "share": 5 }
      },
      {
        "id": "drove",
        "legs": ["road", "footpath"],
        "load": { "kind": "drove", "head": 40, "loss": 3 },
        "crew": [{ "occupation": "drover", "persons": 1 }],
        "speed": 15,
        "tariff": { "money": 1, "per": 10 }
      }
    ]
  },
  "legs": {
    "fielded": 250,
    "kinds": [
      { "id": "road" },
      { "id": "footpath" },
      { "id": "river", "water": true, "tariff": 800, "depot": "granary", "serve": "official-first" }
    ]
  },
  "gateways": [
    {
      "id": "river-port",
      "modes": ["barge", "ox-cart"],
      "capacity": [{ "season": "sailing", "tonnes": 60 }, { "tonnes": 15 }],
      "closures": [{ "when": { "switch": "dearth", "values": ["declared"] }, "direction": "outward", "goods": ["wheat", "rye", "flour"] }],
      "delays": [{ "when": { "switch": "plague", "values": ["abroad"] }, "outside_market": "rouen", "days": 40 }],
      "caps": [{ "outside_market": "rouen", "money": 240000000 }]
    },
    { "id": "road-gate", "modes": ["ox-cart", "drove"], "inward": ["wheat", "rye", "ale", "salt"] }
  ],
  "outside_markets": [
    {
      "id": "rouen",
      "region": "delta",
      "goods": [
        {
          "good": "wheat",
          "sells": { "price": { "kind": "harvest", "group": "grain", "factor": 1100, "response": 1500 } },
          "buys": { "price": { "kind": "harvest", "group": "grain", "factor": 900, "response": 1500 }, "quantity": 500000000 }
        },
        {
          "good": "herring",
          "sells": {
            "price": {
              "kind": "dated",
              "entries": [{ "from": { "year": 1300, "month": 1, "day": 1 }, "price": { "money": 1, "per": 8 } }, { "from": { "year": 1348, "month": 6, "day": 1 }, "price": { "money": 1, "per": 5 } }]
            }
          }
        },
        { "good": "silver", "sells": { "price": { "kind": "fixed", "price": 21500 } }, "buys": { "price": { "kind": "fixed", "price": { "money": 41000, "per": 2 } } } }
      ],
      "terms": { "share": 500, "due": { "kind": "mark", "mark": "michaelmas" } }
    }
  ],
  "consignments": [
    {
      "id": "granary-to-rouen",
      "when": { "switch": "dearth", "values": ["normal"] },
      "actor_kind": "commune",
      "fund": "granary",
      "good": "wheat",
      "origin": { "kind": "store", "store_kind": "granary" },
      "destination": { "kind": "outside-market", "outside_market": "rouen" },
      "quantity": { "kind": "above-reserve", "reserve": 100000000 },
      "season": "sailing",
      "trips": 4,
      "carrier": { "kind": "hired", "mode": "barge" },
      "commission": 30
    }
  ]
}
```

### Groups of goods

A group of goods is a set of goods that a household buys at one market. Every good but a flow good is in exactly one group, and a flow good, which is never stocked or sold at a market, is in none. A group has:

- `id`;
- `goods`: its goods, at least one.

### Forms of market

A form of market is a kind of place where goods are offered and households buy: a market place held on stated days, or standing retail frontage open every day. The markets themselves are shared facilities of the city document, each of a form. A form has:

- `id`;
- `days`: optional. The mark of the calendar on whose days a market of the form is held. A market day that differs from one settlement to the next, so that neighbouring markets fall on different days, is a mark whose date is a slot ([Date expressions](#date-expressions)). Absent, a market of the form is open every day.
- `after_dark`: optional, false if absent. Whether it trades after dark as well as by daylight, as a night market does.
- `places`: optional. The [kinds of work](#kinds-of-work) at which a market of the form is held, such as a market hall or a market place, at least one, each declared, given once, and among the places of no other form. Each is a building type or open ground. Every such work of a settlement is a market of the form. Absent, a run holds no market of the form.
- `groups`: the groups of goods sold there, at least one, each given once.
- `sale_only`: optional. The sale-only rule: within the jurisdiction of each actor of the kind `actor_kind` ([M35](mechanisms.md#m35-corporate-actor)), the goods it holds for may be sold only at markets of the form. `goods`, optional, are those goods, each given once and each sold at the form; absent, it holds for every good the form sells.
- `compulsory`: optional, false if absent. Whether the rural units of the district a market of the form serves must bring their surplus of the goods it sells to it.
- `settlement`: optional. What else a buyer may pay in besides money, written as the settlement of [obligation terms](#obligation-terms) whose one part is money: `media`, goods each with a `rate` that converts money into it, and `chosen_by`, `payer` for the buyer or `payee` for the seller. This expresses barter and payment in the staple. A switched value. Absent, buyers pay in money.

A form has no condition. A market that opens only under a value of a switch, such as a charter, is held on a mark with that condition.

### Price rules

Each good but a flow good and the money good has one price rule. A flow good has a fee instead ([Flow goods](#flow-goods)), and the money good's price is its par ([The money good](#the-money-good)). A price has:

- `good`;
- `reference`: the reference price, a [price](#prices). It is the starting price, the value of the good in a household's wealth, and the base of thresholds and of a bound given as a multiple.
- `rule`: optional. How the price is set, an object whose `kind` is one of the rules below. Absent, by the market rule with the section's parameters.
- `bounds`: optional. The ceilings and floors that actors may set on the price.

`market_rule` and a `market` rule have:

- `damping`: the share of the gap between supply and the target, as a share of the target, by which the price moves in a day, in thousandths, from 1 to 1000;
- `step`: the largest move of the price in a day, in thousandths of the price, from 1 to 999, so that a step down never takes the price to nothing;
- `carry_over`: for a good that a crop yields, the days of usual demand held over beyond the next harvest. The target is the days to the good's next harvest and the carry-over, so the price is lowest after the harvest and rises as the stock is eaten;
- `days`: for any other good, the days of usual demand that make the target, at least 1.

A good that no crop yields, but that a recipe worked in a household or a rural unit makes from such a good without another input, such as threshed grain or new wine, has the target of the good it is made from, with the section's `carry_over`. Any `days` of its own have no effect.

The target is a quantity: the days it is stated in times the good's usual daily demand. A good that nobody usually buys has a target of 0, against which a gap cannot be divided; its price falls by the full step each day while there is any supply, and holds while there is none.

`market_rule` has all four. A `market` rule has any of them, and the section's parameter stands for each it does not have, but it has a carry-over only for a good that a crop yields and days of demand only for one that no crop yields.

The rules are:

- `market`: the default, the design's damped daily step, set by the city's supply against the target. Supply is what owners would sell. It counts goods in transit to the city, and not what a buyer keeps for its own use. Nothing bounds the price at the landed cost of imports, which affect it only by arriving.
- `derived`: the cost of the inputs of `recipe` at the day's prices, with an allowance, over the recipe's output of the good. This expresses an assize of bread and ale. The recipe makes the good and has an input. A recipe whose inputs are all flow goods has an allowance, so that the price is not nothing. Each input counts at its price, the money good at par and a flow good at nothing, and its by-products bear none of the cost. `allowances`, optional, gives what the maker is paid for each unit of some inputs, each with `good`, an input of the recipe given once, and `price`, a [price](#prices) for each unit of it, which is part of what the buyer pays the maker. A fee taken in kind for working the recipe ([M42](mechanisms.md#m42-levy)) is added to the cost when the section of levies gives one. Derived prices are worked out in order of dependence, and a derived price that depends on itself, through the derived prices of its inputs, is refused.
- `posted`: the price that the actor with a [monopoly](#monopolies-of-goods) of the good posts ([M44](mechanisms.md#m44-monopoly-of-a-good)), which `levies.json` declares. Its reference price is the price posted at the start. An actor posts it, so it has no bounds, and the good has no market price.

A bound is a ceiling or a floor that an actor sets on the market price in its jurisdiction. A bound has:

- `when`: optional. A [condition](#conditions). Absent, it is always in force.
- `bound`: `ceiling` or `floor`.
- `limit`: the price it holds to, an object whose `kind` is `multiple`, with `factor`, a multiple of the reference price in thousandths, from 1 to 1,000,000; or `sum`, with `price`, a [price](#prices).
- `actor_kind`: the kind of actor ([M35](mechanisms.md#m35-corporate-actor)) that sets it.
- `compensation`: optional. For a ceiling only, a [price](#prices) that the actor pays the seller for each unit sold under the ceiling. Absent, nothing.

Where several bounds are in force, the price is raised to the highest floor and then lowered to the lowest ceiling, so that a ceiling below a floor prevails. No other field of a price depends on a switch.

Every price the simulation computes from another is held at no more than the highest price it holds, less than 2³¹ base units for an item (`tenure_core::fixed::Price::MAX`), and at no less than the smallest positive price, 2⁻³² of a base unit for a thousandth of an SI unit or an item. A computation that would pass either gives that price, so that no price reaches nothing and stays there. Such prices are the market price after a day's step, a derived price, a bound, a rate or conversion at a factor of the market price ([Rate tables](#rate-tables), [Conversions](#conversions)), and the price at a restriction's leak factor ([Restrictions](#restrictions)). Loading refuses a product it can see that would pass it, or would round to nothing: a bound given as a multiple of the reference price.

### Stockholding rules

A stockholding rule is how a kind of owner acquires a stock of a good, keeps part for its own use and lets the rest go ([M19](mechanisms.md#m19-stockholding-rule)). It covers a household whose income arrives in a good, a merchant who buys to resell, a public granary with a buying and a selling price, and an institution filled by levy and emptied by rations. `stockholding` has:

- `response`: how much faster than its pace an owner releases stock as the price rises, unless a rule gives its own: the rise in the rate, as a share of the paced rate, for each 1000 thousandths by which the day's price exceeds the reference price, and in proportion for less. Below the reference price the rate falls in the same proportion, to no less than nothing. In thousandths, at most 1,000,000. With 1000, stock goes twice as fast at twice the reference price and half as fast at half of it.
- `rules`: optional. The rules. An owner's rules, in the order given, are also the order in which it sells stock when short of money.

A rule has:

- `id`;
- `when`: optional. A [condition](#conditions), under which the rule holds. A public stock that buys or sells only in a dearth, or at other prices then, is a rule for each value of the switch, each with a condition.
- `owner`: the kind of owner it applies to, an object whose `kind` is one of `class`, the households of a `class` ([M27](mechanisms.md#m27-class)); `establishment`, the establishments of an `establishment_kind` ([M30](mechanisms.md#m30-occupation-and-posts)); `fund`, a kind of `fund` ([M37](mechanisms.md#m37-fund)) of the actors of an `actor_kind` ([M35](mechanisms.md#m35-corporate-actor)); and `rural-unit`, the rural units, for what their households hold together.
- `good` or `need`, not both: the good it applies to, which is neither a flow good nor the money good, or the need ([M11](mechanisms.md#m11-need)) to whose goods it applies. A rule for a need holds only the members that a stock can be held of, leaving out flow goods and the money good, and the need has at least one such member.
- `keep`: optional. What the owner keeps back for its own use before it lets any go. Absent, nothing. It has:
    - `consumption`: optional, false if absent. Whether it keeps what it will consume until its next receipt, the inputs of its [recipes](#recipes) included, as a miller keeps grain to grind. The recipes of a rural unit include those that its households work, such as threshing and baking at home.
    - `seed`: optional, false if absent. Whether it keeps the seed for its next sowing. Only a good that is the seed of a crop, or a need with such a good, is kept for seed.
    - `reserve`: optional. A reserve beyond these, an object whose `kind` is `days`, with `days` of the owner's use, at least 1, or `share`, with `share` of its receipts, in thousandths from 1 to 1000.
    - `turnover`: optional. The share of the reserve sold and bought again each year, so that it does not spoil, in thousandths from 1 to 1000. Only a rule with a reserve has it.
- `buy`: optional. The ways the owner buys the good besides what it receives, each given once, each an object whose `kind` is one of:
    - `after-harvest`: after a harvest, up to its storage and its balance, when the rise in price it expects before the next harvest exceeds the cost of storing. Only a good that a crop yields, or a need with such a good, is bought so.
    - `gateway`: at a gateway, from an [outside market](#outside-markets), when the city has too little of it. An owner who buys it to sell again does so only if the city's price also exceeds the landed cost, tolls and duties included. Some outside market sells the good, or one of the need's goods.
    - `public`: for a public stock, at `price`, a [stock price](#stock-prices), up to `limit`, the most it buys in a year, at least 1, and to what its fund holds. Only a rule for a good whose owner is a kind of fund buys so.

  Absent, the owner holds only what it receives.
- `release`: optional. How the owner lets the good go, an object whose `kind` is one of:
    - `paced`: the design's rule, at the rate that would make the stock last to the next receipt, faster as the price rises. `response`, optional, replaces the section's. `multiplier`, optional, is a multiple of the rate in thousandths, from 1 to 1,000,000, and 1000 if absent: a switched value, so that a switch can force a release, as against engrossing, or hold one back.
    - `public`: for a public stock, sale at `price`, a [stock price](#stock-prices), while the market price is above `threshold`, which is a multiple of the reference price or a sum, written as a bound's `limit` is ([Price rules](#price-rules)). Only a rule for a good whose owner is a kind of fund releases so.

  Absent, `paced` with the section's response and no multiplier.
- `channel`: optional. Where what is let go goes, an object whose `kind` is one of `market`, sale on a market ([M17](mechanisms.md#m17-market)); `distribution`, the [distribution](#distributions) `distribution`, which gives the rule's good or need from the stock of a fund of its kind of actor that owns under the rule; `loan`, loans in the good of the kind `loan` ([M48](mechanisms.md#m48-loan)); and `consignment`, the `consignment` named ([Consignments](#consignments)), whose owner is the rule's kind of fund, which takes its goods from a store or a depot, where the stock is held, whose good the rule holds, and which stands while the channel goes to it. A switched value. Absent, sale on a market.
- `recourse`: optional, false if absent. Whether the owner sells the stock when short of money, as a step of its recourse ([M50](mechanisms.md#m50-recourse)), in the order of its rules. A class that sells so follows a [recourse list](#recourse) with a `stock` step, and a fund that sells so follows a [deficit rule](#deficit-rules) with one.
- `export`: optional, false if absent. Whether the owner sends the good to an [outside market](#outside-markets): what it lets go beyond what the city's markets are short of, or all of it where prices move and the outside market returns more than the city's price. Some outside market buys the good, or one of the need's goods.

An owner has at most one rule for a good under any values of the switches: no two rules for the same kind of owner apply to the same good, through its own `good` or a need it fills, unless their conditions are on the same switch and share no value.

An owner may hold a good that a rule could name while no rule for it is in force. A rural unit then delivers its surplus as the design gives ([Design](../Design.md#the-hinterland)), and keeps back the inputs of its recipes too, such as must for making wine. Any other owner does this:

- It keeps back what it and the institutional households it keeps will consume, sow or use in recipes until its next receipt of the good, and what it must pay or send in the good by then, such as a due, a levy, a remittance, a loan, an office's portion or a consignment. Where it expects no receipt, it counts to the next harvest for a good that a crop yields, and a year ahead for any other.
- It also keeps the goods it uses as capital, its durables in use, the animals of the institutional households it keeps, and any reserve of the good that its [fund](#funds)'s surplus rule holds.
- It sells the rest on a market by the `paced` release, to last to the same day, with the section's `response`, or a response of 0 where the ruleset has no `stockholding`. A household, institutional or not, that gets the good only by buying it sells none.
- It buys none to hold and exports none.

#### Stock prices

A price at which a public stock buys or sells is an object whose `kind` is one of `sum`, with `price`, a [price](#prices); `multiple`, with `factor`, a multiple of the good's reference price in thousandths, from 1 to 1,000,000, which times the reference price is a price the simulation holds; and `market`, with `factor`, a multiple of the day's market price in thousandths, from 1 to 1,000,000, above 1000 for a premium and below it for a discount.

### Kinds of store

A kind of store is a kind of storage, with the rate at which it loses each group of goods, a capacity, and optionally the right to hold goods that belong to someone other than its keeper ([M20](mechanisms.md#m20-store)). Every stock has a store, and goods held for another stay their owner's, so ownership can pass by sale in store without the goods moving. A kind has:

- `id`;
- `attached`: where stores of the kind lie, at least one, each kind of place given once, each an object whose `kind` is one of:
    - `building`: in buildings of the [building types](#kinds-of-work) that list the kind among their stores. Some building type in [`settlements.json`](#settlements-and-works) lists it, which the final pass described under [References between sections](#references-between-sections) checks.
    - `dwelling`: in the dwellings of households of `classes`, optional, each given once, and every class if absent. A household has one store in its dwelling, so no two kinds lie in the dwellings of one class.
    - `rural-unit`: in rural units, one store to each of a unit's households.
    - `depot`: at depots on routes ([M22](mechanisms.md#m22-route-leg), [M24](mechanisms.md#m24-consignment)).
- `losses`: optional. The rate at which the kind loses some groups of goods, each with a `group`, given once, a `share`, in thousandths, at most 1000, and `days`, at least 1, as a [loss](#losses) is written, except that a share of 0 is a store that loses none of the group. A good of a group not given is lost at its own `keeping` rate, as in a household's store.
- `capacity`: the goods one store of the kind holds, in kilograms of chargeable mass ([Goods](#goods)), at least 1. Chargeable mass is used so that a bulky good fills a store as it fills a cart.
- `custody`: optional. The terms on which the kind holds goods that belong to others. Absent, it holds only its keeper's goods. It has:
    - `rent`: optional. What the owner pays the keeper, an object whose `kind` is `money`, with `money` base units, at least 1, for each `per` kilograms of chargeable mass held for each `days` days, each at least 1; or `share`, a `share` of the goods held, in thousandths from 1 to 1000, taken over each `days` days, at least 1. Absent, nothing.
    - `liable`: optional, false if absent. Whether the keeper pays the owner the value of what is lost in store.
- `fireproof`: optional, false if absent. Whether goods in it survive a fire ([M58](mechanisms.md#m58-hazard)).

No field of a stockholding rule but its condition, its multiplier and its channel, and no field of a kind of store, depends on a switch.

### Carriage

Carriage is how goods move: by modes, each with a load, a speed, a tariff for each tonne-kilometre that is the same for every good, and the capital and crew it takes ([M21](mechanisms.md#m21-carriage-mode)). Carriage is reserved before goods move and is charged in money and in the crew's hours. `carriage` has:

- `walking_speed`: the speed at which a person walks, in metres an hour, at least 1. Walkers use the street segments of every kind of leg that is not on water.
- `modes`: optional. The modes of carriage.

A mode has:

- `id`;
- `legs`: the kinds of leg that it can use, at least one, each given once. Street segments carry the same kinds, so these are also the segments it can use.
- `forbidden`: optional. Where and when a city forbids the mode, each with `when`, an optional [condition](#conditions); `actor_kind`, the kind of actor ([M35](mechanisms.md#m35-corporate-actor)) in whose jurisdiction it is forbidden; and `hours`, optional, `daylight` or `dark`, the hours in which it is forbidden, and every hour if absent.
- `load`: what one unit of the mode carries, an object whose `kind` is one of:
    - `goods`: goods up to `kilograms` of chargeable mass ([Goods](#goods)), at least 1;
    - `drove`: livestock, which carry themselves. `head` is the head one unit drives, at least 1, and `loss` the share of the head lost on each day of the way, which stands also for weight lost, in thousandths, at most 1000. A drove carries its accumulated loss in thousandths of a head and loses a whole head each time that total reaches one, so a drove of one animal arrives whole or not at all.
- `capital`: optional. The capital that one unit takes, each with a `good` that can serve as capital ([Goods](#goods)), given once, and a `quantity`, in thousandths of its unit or in items, at least 1. Absent, it takes none, as a porter does.
- `crew`: the crew of one unit, at least one, each with an `occupation` ([M30](mechanisms.md#m30-occupation-and-posts)), given once, and the number of `persons`, at least 1.
- `speed`: the kilometres it goes in a day, on land and on still water, at least 1.
- `tariff`: what the shipper pays the carrier for each tonne-kilometre of chargeable mass, a [charge](#charges).
- `official`: optional. The tariff for an actor's official traffic, a charge. Absent, official traffic pays the tariff.
- `upstream` and `downstream`: optional. The speed and tariffs against and with the current, on a leg that has one, for a mode that uses a kind of leg on water. Each has any of `speed`, `tariff` and `official`, at least one, each replacing the mode's own; it has `official` only if the mode does. Absent, the mode goes and is paid as on still water.
- `loss`: optional. The share of a cargo lost on the way, to the spoilage account, an object whose `kind` is `distance`, with the `share` lost for each hundred kilometres, or `voyage`, with the `share` lost on each voyage, which is each run of legs that the cargo goes by the mode without changing to another. The share is in thousandths, from 1 to 1000. Absent, nothing is lost. A drove has no `loss`, since it loses head by its load's.
- `handling`: optional. What it takes to load a tonne onto the mode at each change of mode and each relay station: `minutes`, the minutes a tonne takes, by which the shipment is delayed; `charge`, optional, what the shipper pays the handlers for each tonne, a charge, and nothing if absent; and `stations`, optional, the kilometres between relay stations along the mode's way, at least 1, at each of which the cargo is handled again, as at a post-station. Absent, loading costs neither time nor money.

The shipper pays the tariff of each leg times the leg's kind's multiplier. Who receives it follows [M21](mechanisms.md#m21-carriage-mode): the households whose hours were used on a rural unit's route, the outside world beyond the map, and the carrier's household or establishment inside the plane. A carrier's food and a drove's pasture are inside the tariff.

No field of a mode but the condition of a ban depends on a switch.

#### Charges

A charge is a sum of money for a number of tonnes, or of tonne-kilometres for a tariff, so that a charge of a fraction of a base unit is written for as many as make it whole:

- `money`: the base units, a number, at least 0;
- `per`: optional, 1 if absent. The number of tonnes or tonne-kilometres it is paid for, a number, at least 1.

### Kinds of leg

A kind of leg is a kind of route leg, such as a road, a footpath, a river, a canal, a lake or the sea ([M22](mechanisms.md#m22-route-leg)). Route legs are features of the region layer, each of a kind, and street segments carry the same kinds, so that a canal through a town is a segment for boats. What every leg of a kind shares is the kind's; a leg's length and the flow of its water are the city document's ([upper-layers.md](upper-layers.md#route-legs)). `legs` has:

- `fielded`: the most of the labour a rural unit has left in a month, after its crop tasks and dues ([M32](mechanisms.md#m32-labour-budget)), that it fields to carry on its routes, in thousandths, from 1 to 1000. A leg of a rural unit's route carries in a month the lesser of what the unit's carrying capital and what that labour can move, at each mode's load and speed; a mode with no capital is limited by labour alone.
- `kinds`: optional. The kinds of leg, at most 65,536.

A kind has:

- `id`;
- `water`: optional, false if absent. Whether legs of the kind are on water. A city with segments on water has a second pair of travel tables for carriage by water.
- `season`: optional. The mark of the calendar outside whose days legs of the kind are closed. Absent, they are always open.
- `tariff`: optional. The multiple of a mode's tariff charged on legs of the kind, in thousandths, from 1 to 1,000,000, and 1000 if absent, as a broad, slow river is cheaper than its mode's tariff.
- `depot`: optional. A kind of store attached to depots ([Kinds of store](#kinds-of-store)) that lies at each point where cargo changes mode onto or off a leg of the kind, as a granary at a landing. Absent, there is none.
- `serve`: optional. The order in which shipments are served when a leg of the kind is full: `arrival`, in order of arrival; `official-first`, an actor's official traffic first and the rest in order of arrival; or `proportion`, each shipment in proportion to what it sought. Absent, `arrival`.

No field of a kind of leg depends on a switch. A work whose condition scales or closes a leg is a kind of work of the `leg` form with an [effect](#effects) on the route ([M55](mechanisms.md#m55-work)). A channel that is also a leg for boats gives its kind of leg and the flow it needs to be navigable among the [kinds of water](#water-networks) ([M56](mechanisms.md#m56-water-network)). The capacity that an actor's own fleet adds to a leg belongs to a section not yet part of the format. The capacity that labour owed for carriage adds to a leg comes from the [labour obligations](#labour-obligations) used on legs of its kind. The fixed capacity of a leg beyond the map is the scenario's.

### Kinds of gateway

A gateway is where a route from outside enters the plane, as a feature of the region layer; a quay inside the plane may be one ([M23](mechanisms.md#m23-gateway-and-outside-market)). Each gateway of the city document is of a kind ([upper-layers.md](upper-layers.md#gateways)), and what every gateway of a kind shares is the kind's. A kind has:

- `id`;
- `modes`: the modes of carriage ([Carriage](#carriage)) that reach it, at least one, each given once.
- `capacity`: optional. The tonnes of chargeable mass ([Goods](#goods)) that pass it in a day, by season, each entry with `season`, optional, a mark of the calendar whose days are the season, and `tonnes`, at least 1. On each day the first entry whose season holds applies, and an entry without a season holds on every day, so only the last may be without one. On a day in no entry's season the gateway is closed. Absent, it has no limit, as in builder mode's unlimited imports.
- `inward` and `outward`: optional. The goods open to pass into and out of the city, each given once, none a flow good. Absent, every good but a flow good. An empty list closes that way to every good.
- `closures`: optional. Goods closed while a switch has some values, each with `when`, a [condition](#conditions); `direction`, optional, `inward` or `outward`, and both if absent; `goods`, optional, each given once, none a flow good, and every good if absent; and `outside_market`, optional, the [outside market](#outside-markets) from or to which they are closed, and every one if absent.
- `delays`: optional. Delays laid on arrivals, as a quarantine is ([M61](mechanisms.md#m61-disease)), each with `when`, an optional condition; `outside_market`, optional, the outside market whose arrivals it is laid on, and every arrival if absent; and `days`, at least 1.
- `caps`: optional. Caps on the yearly value of trade, each with `outside_market`, given once in the list, and `money`, the most its trade through a gateway of the kind comes to in a year, in base units, at least 1.

No field of a kind of gateway but the conditions of its closures and delays depends on a switch.

### Outside markets

An outside market is a named place in the outside world that sells and buys goods at its own prices ([M23](mechanisms.md#m23-gateway-and-outside-market)). The ruleset declares the outside markets and their prices; the scenario places them behind gateways, with the outside legs between, and may replace their prices. Trade through a gateway is purchase from or sale to an outside market, with carriage on the outside legs paid to the outside world. A market has:

- `id`;
- `region`: optional. The weather region ([Harvest variation](#harvest-variation)) it lies in, whose harvest factor its harvest prices read.
- `goods`: the goods it sells or buys, at least one, each given once, none a flow good. Each has `good`; `sells`, optional, what it sells of the good, to be imported; and `buys`, optional, what it buys of it, to be exported; at least one of the two. Each of `sells` and `buys` has `price`, an outside price, and `quantity`, optional, the most it sells or takes in a year, in thousandths of the good's unit or in items, at least 1, and no limit if absent.
- `terms`: optional. The terms of payment: `share`, the share of the goods' price paid on the day, in thousandths from 0 to 999; and `due`, when the rest falls due, a [date expression](#date-expressions) after the day of the trade, so one counted from it is at least 1 day. The rest is a row of the ledger ([M7](mechanisms.md#m7-obligation)) with the outside world as creditor on a purchase and as debtor on a sale. Outside carriage is paid on the day. Absent, the whole price is paid on the day.

An outside price is an object whose `kind` is one of:

- `fixed`: `price`, a [price](#prices) that does not change.
- `dated`: `entries`, a table of at least one price by date, each with `from`, a [date](#the-calendar), and `price`, a price. Each holds from its date until the next, and the first holds also before its date. The dates are in order, each after the one before it, and all are in the declared year or none is.
- `harvest`: a multiple of the good's reference price ([Price rules](#price-rules)) that moves with the harvest factor ([M15](mechanisms.md#m15-harvest-variation)) of the market's region, for a market that gives one. `group` is the crop group whose harvest factor it reads; `factor` the multiple at a harvest factor of 1000, in thousandths, from 1 to 1,000,000, which times the reference price is a price that checks; and `response` the rise in the price, as a share of that multiple, for each 1000 thousandths by which the harvest factor falls below 1000, and in proportion for less, in thousandths, at most 1,000,000. Above 1000 the multiple is divided by one plus the same share of the rise above 1000: with a factor of 1100 and a response of 1500, the price is 1.1 times the reference price at a harvest factor of 1000, 1.925 times it at 500, and 0.44 times it at 2000. Harvest factors have a floor but no ceiling, so dividing keeps the price above nothing however good the harvest. The simulation holds the price it computes, like every price it computes from another ([Price rules](#price-rules)), between the smallest positive price and the highest price it holds. The money good has no reference price, so it has no harvest price.

A market that sells and buys a good at fixed prices buys at no more than it sells. Owners import what the city has too little of, those who sell it again only if the city's price exceeds the landed cost, and export what the city has enough of ([Stockholding rules](#stockholding-rules)).

No field of an outside market depends on a switch. A table by date, or a harvest price, is how its prices change over a run.

### Consignments

A consignment is a standing order by which the actors of a kind move a good of one of their funds: from where it is collected to their stores, between their stores, or to an outside market to be sold for them, in quantities that the order sets and not the price ([M24](mechanisms.md#m24-consignment)). The stores, depots and routes it uses are places of the city document. A consignment has:

- `id`;
- `when`: optional. A [condition](#conditions), under which the order stands.
- `actor_kind` and `fund`: the kind of actor ([M35](mechanisms.md#m35-corporate-actor)) whose order it is, and the kind of fund ([M37](mechanisms.md#m37-fund)) whose goods it moves.
- `good`: the good, which is neither a flow good nor the money good.
- `origin`: where the goods are taken from, an object whose `kind` is one of `store`, the actor's stores of a `store_kind` ([Kinds of store](#kinds-of-store)); `collection`, the collection point of a `levy` ([M42](mechanisms.md#m42-levy)); `depot`, the actor's depots of a `store_kind` that lies at depots; and `gateway`, the gateways of a `gateway_kind`, where the actor's goods arrive from outside, which lets the good pass inward.
- `destination`: where they are taken to, an object whose `kind` is `store`, the actor's stores of a `store_kind`, or `outside-market`, an `outside_market` that buys the good, where it is sold for the actor, and which some kind of gateway lets the good pass outward to.
- `quantity`: how much is sent, an object whose `kind` is one of `quota`, a yearly `quantity`, at least 1; `share`, a `share` of what the origin receives, in thousandths from 1 to 1000; and `above-reserve`, whatever the origin holds above a `reserve`, at least 0. Quantities are in thousandths of the good's unit or in items.
- `season`: optional. The mark of the calendar whose days are the season in which the trips are made. Absent, any day.
- `trips`: the number of trips in a year, spread over the season, at least 1.
- `carrier`: who carries the goods, an object whose `kind` is one of:
    - `fleet`: the actor's own fleet, its capital in a `mode` of carriage, crewed from its institutional households ([M34](mechanisms.md#m34-institutional-household)) of the kind `crews`, to whom it pays wages and rations;
    - `hired`: carriers hired at the tariff of a `mode` of carriage;
    - `owed`: carriage owed to the actor under a labour `obligation` ([M33](mechanisms.md#m33-labour-obligation)) that owes days and is used for the carriage of consignments;
    - `payer`: the payers of the levy, as part of what they owe ([M7](mechanisms.md#m7-obligation)), up to a `distance` in metres, at least 1. Only a consignment from a levy's collection point is carried so.

  A fleet or hired carriers that take goods from gateways come by a mode that reaches gateways of the kind.
- `depots`: optional. The depots on the way, each with `store_kind`, a kind of store that lies at depots, given once in the list; `target`, optional, the stock each depot keeps, with `when`, an optional condition, and `quantity`, at least 1, and none if absent, so that the depot only passes the goods on; and `purchase`, optional, how a depot buys locally to make up a shortfall of its target, with `when`, an optional condition, and `fund`, the kind of fund of the actor that pays. Only a depot with a target buys.
- `commission`: optional. For an outside market, the agent's commission, as a share of the proceeds in thousandths from 1 to 1000. Absent, none.
- `proceeds`: optional. For an outside market, the kind of fund of the actor to which the proceeds are paid. Absent, the fund whose goods were sold.

A stockholding rule whose channel is a consignment lets go into it what it releases ([Stockholding rules](#stockholding-rules)). No field of a consignment but its condition and those of its depots' targets and purchases depends on a switch. Through traffic, which enters at one gateway and leaves at another and stays the outside world's, is the scenario's.

### Checks

Loading checks the section in this order, and reports the first failure, naming the field:

- The groups: there are at most 8; each has a good; each good is declared, is not a flow good and is in no other group, nor twice in its own; and every good but a flow good is in a group.
- Each form: its days are a mark of the calendar; its places, if given, are at least one, none twice, and none a place of an earlier form; it sells a group, gives none twice, and each is declared; the goods of its sale-only rule are declared, given once and sold at the form; and its settlement, under every value, checks as the settlement of [obligation terms](#obligation-terms) whose one part is money.
- The market rule: its damping is from 1 to 1000, its step from 1 to 999, and its days are at least 1.
- Each price: its good is declared, is neither a flow good nor the money good, and has no earlier price; its reference price checks; a market rule's damping is from 1 to 1000 and its step from 1 to 999, it has a carry-over only for a good that a crop yields, and days, at least 1, only for a good that none yields; a derived rule's recipe is declared, makes the good and has an input, each allowance is an input of the recipe, given once, with a price that checks, and a recipe whose inputs are all flow goods has an allowance; a posted price has no bounds; and each bound's condition checks, a multiple is from 1 to 1,000,000 and times the reference price is a price that checks, a sum is a price that checks, and only a ceiling has a compensation, which is a price that checks.
- Every good but a flow good and the money good has a price.
- No derived price depends on itself.
- The stockholding rules: the response is at most 1,000,000. Each rule: its condition; it has a good or a need and not both; its good is declared and is neither a flow good nor the money good, and its need is declared and has a member that is neither; it keeps seed only of a good that is the seed of a crop, a reserve of days has at least 1 and a reserve of a share is from 1 to 1000, and only a rule with a reserve has a turnover, from 1 to 1000; it gives no way of buying twice, buys after a harvest only a good that a crop yields, and buys as a public stock only for a good and a kind of fund, at a stock price that checks and with a limit of at least 1; a paced release's response is at most 1,000,000 and its multiplier from 1 to 1,000,000 under every value; a public release is only for a good and a kind of fund, with a threshold that checks as a bound's limit does and a stock price that checks; and its channel checks under every value. No two rules for the same kind of owner apply to the same good unless their conditions are on one switch and share no value.
- Each kind of store: it is attached to a kind of place, gives none twice, and the classes of a dwelling are given once; each loss names a declared group of goods, given once, with a share of at most 1000 and days of at least 1; its capacity is at least 1; and a rent in money has money, kilograms and days of at least 1, and a rent in a share a share from 1 to 1000 and days of at least 1. No two kinds lie in the dwellings of one class.
- Carriage: the walking speed is at least 1. Each mode: it uses a kind of leg, gives none twice, and each is declared; each ban's condition checks; a load of goods is at least 1 kilogram, and a drove drives at least 1 head and loses at most 1000 thousandths a day and has no `loss`; each good of its capital is declared, can serve as capital, is given once and has a quantity of at least 1; it has a crew, each occupation given once with at least 1 person; its speed is at least 1; its tariff and official tariff are charges that check; an upstream or downstream is only for a mode that uses a kind of leg on water, gives a speed or a tariff, with a speed of at least 1 and charges that check, and gives an official tariff only for a mode that has one; a loss is a share from 1 to 1000; and its handling's charge checks and its distance between stations is at least 1.
- The kinds of leg: the share fielded is from 1 to 1000, and there are at most 65,536 kinds. Each kind: its season is a mark of the calendar; its tariff is from 1 to 1,000,000; and its depot is a declared kind of store that lies at depots.
- Each kind of gateway: a mode of carriage reaches it, none is given twice, and each is declared; each capacity's season is a mark of the calendar, only the last has no season, and its tonnes are at least 1; the goods open to pass each way, and those of each closure, are declared, are not flow goods and are given once; each closure's and delay's condition checks, and each outside market they name is declared; each delay is at least 1 day; and each cap names a declared outside market with no earlier cap, and is at least 1 base unit.
- Each outside market: its region is a declared weather region; it trades a good; each good is declared, is not a flow good, is given once and is sold or bought; a fixed price checks; a table by date has a price, each date is a day of the calendar after the one before it, all are in the declared year or none is, and each price checks; a harvest price is not for the money good, is for a market with a region, names a declared crop group, has a factor from 1 to 1,000,000 that times the reference price is a price that checks, and a response of at most 1,000,000; each yearly quantity is at least 1; a good sold and bought at fixed prices is bought at no more than it is sold; and its terms pay a share from 0 to 999 on the day and fall due on a date expression that checks, after the day of the trade.
- Each consignment: its condition checks; its good is declared and is neither a flow good nor the money good; a store or depot of its origin or destination is a declared kind of store, a depot one that lies at depots; a gateway of its origin is a declared kind that lets the good pass inward; an outside market of its destination is declared and buys the good, and some kind of gateway lets the good pass outward; a quota is at least 1, a share from 1 to 1000 and a reserve at least 0; its season is a mark of the calendar and its trips are at least 1; a fleet's or hired carrier's mode is a declared mode of carriage that, for a consignment from gateways, reaches gateways of the kind, and payers carry only from a levy's collection point, for a distance of at least 1; each depot is a kind of store that lies at depots, given once, its target's and purchase's conditions check, its target is at least 1, and it buys only with a target; and only a consignment to an outside market has a commission, from 1 to 1000, or names where the proceeds go.
- The stockholding rules again: a rule that buys at a gateway holds a good that some outside market sells, and one that exports a good that some outside market buys; and under every value of its channel, a consignment it names is declared, stands under some values of the switches under which the rule and that value of the channel hold, judged as rules for one owner are, belongs to the rule's kind of fund, takes its goods from a store or a depot, and moves a good the rule holds.

A charge checks if its money is at least 0 and it is for at least 1 tonne or tonne-kilometre. A stock price checks if a sum is a price that checks, a multiple is from 1 to 1,000,000 and times the reference price is a price that checks, and a market factor is from 1 to 1,000,000.

Every switched value and condition is checked as [above](#values-that-depend-on-a-switch), and a price as under [Prices](#prices). The forms of market, kinds of leg and kinds of gateway that `goods.json` names, and the kinds of gateway that bonds name in `society.json`, are resolved by the final pass described under [References between sections](#references-between-sections), and so are the classes that the stockholding rules and kinds of store name, since the section of society is checked after this one. The kinds of route leg, street segment and gateway that the city document names are resolved against the kinds of leg and of gateway when a city is validated against the ruleset ([validation.md](validation.md#ruleset-keys)). The kinds of establishment that own under stockholding rules, the occupations of carriage crews, the labour obligations that carry consignments and the kinds of institutional household that crew an actor's own fleet are resolved against [`work.json`](#work) by the same pass. The kinds of actor of forms' sale-only rules, bounds on prices, funds that own under stockholding rules, the jurisdictions in which modes of carriage are forbidden, and consignments are resolved against [`actors.json`](#corporate-actors) by the same pass. So are their funds: the funds that own under stockholding rules, and those whose goods consignments move, to which consignments pay their proceeds and from which their depots buy, each a fund of the consignment's kind of actor. The kinds of loan to which stockholding rules let stock go are resolved against [`credit.json`](#credit-and-deficit) by the same pass: each is declared, is lent by the rule's owner, the fund that owns under the rule from its stock or the households of the class that does, and is a loan of the rule's good; only households and funds lend from stock. The levies from whose collection points consignments take goods are resolved against [`levies.json`](#levies-and-transfers) by the same pass: each is paid to the consignment's kind of actor, and is owed or paid in the consignment's good. So is the monopoly of each good whose price is posted, which [`levies.json`](#monopolies-of-goods) declares, and so are the distributions to which stockholding rules let stock go: each is declared, is given by the kind of actor whose fund owns under the rule, gives goods from stock rather than money or goods bought with a budget, and gives the rule's good or need. The places of forms of market are resolved against [`settlements.json`](#settlements-and-works) by the same pass: each is declared, and is a building type or open ground. Building types list the kinds of store they have ([M55](mechanisms.md#m55-work)), so a kind of store does not name them.

## Society

`society.json` holds the section of persons and households:

- `dimensions`: the dimensions of status, at most six ([M25](mechanisms.md#m25-status)).
- `statuses`: the statuses ([M25](mechanisms.md#m25-status)), each within a dimension.
- `bonds`: optional. The bonds ([M26](mechanisms.md#m26-bond)), each attached to a status.
- `transitions`: optional. The transitions between statuses ([M25](mechanisms.md#m25-status)).
- `wealth_bands`: optional. The [bands of wealth](#bands-of-wealth) that classes and kinds of actor fall in, poorest first.
- `classes`: the classes ([M27](mechanisms.md#m27-class)), in order of precedence, highest first, each with its [ladder of wants](#ladders-of-wants) ([M28](mechanisms.md#m28-ladder-of-wants)).
- `dwelling_shares`: optional. The shares of a structure that a dwelling may be, from the largest down.
- `scale`: the scale of [household consumption](#household-consumption) ([M29](mechanisms.md#m29-household-consumption)).

Loading checks the section after the section of markets, stocks and carriage, statuses first, then dimensions, whose birth rules and defaults name statuses, then bonds, which name statuses and are refused without a transition for each way they end, then dwelling shares, then classes, whose dependants name bonds, then transitions, which name statuses and bonds, and the crops of `production.json`, then the classes' ladders of wants, which name transitions, and their staples, which name the recipes of `production.json`, then the transitions that a rung must name, and last the scale. Nothing in it depends on a switch but the [obligation terms](#obligation-terms) of a bond's price and of a transition's payment, a transition's [condition](#conditions), and a general act. The code is in `crates/tenure-core/src/ruleset/society.rs`, that of bonds in `crates/tenure-core/src/ruleset/society/bond.rs`, that of transitions in `crates/tenure-core/src/ruleset/society/transition.rs`, that of ladders of wants in `crates/tenure-core/src/ruleset/society/ladder.rs`, and that of household consumption in `crates/tenure-core/src/ruleset/society/consumption.rs`.

```json
{
  "dimensions": [
    { "id": "freedom", "birth": { "kind": "mother" }, "default": "free" },
    { "id": "estate", "birth": { "kind": "father" }, "default": "commoner" }
  ],
  "statuses": [
    { "id": "free", "dimension": "freedom" },
    { "id": "serf", "dimension": "freedom", "may_leave": false, "keys": [{ "id": "chevage" }] },
    { "id": "slave", "dimension": "freedom", "bondable": true, "own_wages": false, "may_leave": false, "passes_to_children": false },
    { "id": "commoner", "dimension": "estate", "keys": [{ "id": "taille" }] },
    { "id": "noble", "dimension": "estate" },
    { "id": "cleric", "dimension": "estate", "passes_to_children": false, "body": "church" }
  ],
  "bonds": [
    {
      "id": "slavery",
      "status": "slave",
      "entry": [{ "kind": "purchase", "gateways": ["river-port"] }, { "kind": "sale", "who": ["child", "head"] }],
      "price": { "terms": { "denomination": { "kind": "money" } }, "sums": [{ "sex": "female", "amount": 288000 }, { "amount": 240000 }] },
      "powers": ["sell", "bequeath", "hire-out"]
    }
  ],
  "transitions": [
    { "id": "manumission", "from": "slave", "to": "free", "prompt": { "kind": "rate", "rate": 10 }, "age": { "at_least": 15 }, "moves": { "kind": "household" } },
    {
      "id": "enfranchisement",
      "from": "serf",
      "to": "free",
      "prompt": { "kind": "purchase" },
      "payment": { "terms": { "denomination": { "kind": "money" } }, "amount": 120000, "payer": "household", "payee": { "kind": "fund", "actor": "lordship", "fund": "chamber" } },
      "household": true
    },
    { "id": "ennoblement", "from": "commoner", "to": "noble", "prompt": { "kind": "grant", "actor": "crown" }, "household": true }
  ],
  "dwelling_shares": [{ "id": "house" }, { "id": "floor" }, { "id": "room", "floor_per_person": 3 }, { "id": "bed", "by_night": true }],
  "wealth_bands": [{ "id": "poor" }, { "id": "middling" }, { "id": "rich" }],
  "classes": [
    {
      "id": "great",
      "wealth_band": "rich",
      "grades": [{ "id": "noble", "by": { "kind": "status", "status": "noble" } }, { "id": "patrician" }],
      "tests": [{ "statuses": ["noble"] }, { "occupations": ["draper"], "wealth": { "at_least": 240000 } }],
      "dependants": [{ "hire": "servant-by-year", "number": 12 }, { "bond": "slavery", "number": 1, "cap": 4 }],
      "dwellings": [{ "building_type": "hotel", "share": "house" }],
      "ladder": {
        "rungs": [
          { "id": "bread", "want": { "kind": "need", "need": "bread-grain", "quantity": 800 } },
          { "id": "hotel", "want": { "kind": "dwelling", "building_type": "hotel", "share": "house" } },
          { "id": "servants", "want": { "kind": "dependant", "hire": "servant-by-year" }, "obligatory": [{ "kind": "grade", "grade": "noble" }] },
          { "id": "feast", "want": { "kind": "good", "good": "bacon", "quantity": 20000 }, "marks": ["harvest-home"] },
          { "id": "alms", "want": { "kind": "gift", "gift": "alms", "amount": 4800 } },
          { "id": "rents", "want": { "kind": "asset", "asset": "rent-charge", "amount": 24000 } }
        ],
        "protected": "hotel",
        "surplus": "lend"
      }
    },
    {
      "id": "labourer",
      "wealth_band": "poor",
      "tests": [{ "occupations": ["porter", "day-labourer"] }],
      "dwellings": [{ "building_type": "row-house", "share": "room" }, { "building_type": "lodging-house", "share": "bed" }],
      "ladder": {
        "rungs": [
          { "id": "bread", "want": { "kind": "need", "need": "bread-grain", "quantity": 900, "share": 600 } },
          { "id": "bed", "want": { "kind": "dwelling", "building_type": "lodging-house", "share": "bed" } },
          { "id": "room", "want": { "kind": "dwelling", "building_type": "row-house", "share": "room" } },
          { "id": "freedom", "want": { "kind": "purchase", "transition": "enfranchisement" } }
        ],
        "protected": "bed",
        "withhold": "room"
      },
      "staple": { "need": "bread-grain", "good": "rye", "recipe": "bake-at-home", "fallback": "wheat" }
    },
    {
      "id": "poor",
      "wealth_band": "poor",
      "tests": [{ "idle": true }],
      "dwellings": [{ "building_type": "lodging-house", "share": "bed" }],
      "ladder": { "rungs": [{ "id": "bread", "want": { "kind": "need", "need": "bread-grain", "quantity": 700 } }] }
    }
  ],
  "scale": [{ "age": { "below": 14 }, "share": 500 }, { "sex": "female", "share": 800 }, { "share": 1000 }]
}
```

The shares of statuses and classes, the size of households and where a class tends to live are given by the [people priors](#people-priors) in `generation.json`, by kind of settlement and location.

### Dimensions

A dimension of status is a respect in which persons differ in legal standing, such as freedom, estate, civic standing, rank or religion. Every person holds one status in each dimension, and a household's status in each is its head's. A dimension has:

- `id`;
- `birth`: how a child's status in the dimension is set, an object whose `kind` is one of:
    - `mother`, `father` or `household`: the mother's status, the father's, or that of the household the child is born into;
    - `drawn`: held by a share of children whatever their parents' status, as boys were chosen in a levy for a ruler's service or a child was recognised as the holder of a religious office. It has `shares`, the statuses of the dimension, each given once, with the `share` of children that hold it, in thousandths, at least 1, the shares coming to 1000; `age`, optional, the age in years, at least 1, at which a child is found to hold its status by selection or testing, absent if it is drawn at birth; and `sex`, optional, `female` or `male`, the only sex drawn.
- `default`: a status of the dimension, which a person holds when nothing else gives one: a child whose parent's status ends with its holder, a child not yet of the age at which a status is drawn, and a child of the sex not drawn.

### Statuses

A status is a person's legal standing in one dimension. It carries flags and keys that other mechanisms read. A status's identifier is unique across the ruleset, not only within its dimension, so that other sections name a status by its identifier alone. The city document gives a person's status with its dimension ([upper-layers.md](upper-layers.md#persons)). That the dimension is the status's own is a check of the topology tier of static validation ([validation.md](validation.md)), which resolves the document's ruleset keys against the ruleset. A status has:

- `id`;
- `dimension`: the dimension it is a status of.
- The flags, each optional:
    - `holds_property`: true if absent. Whether its holder may hold property.
    - `bondable`: false if absent. Whether its holder may be held under a bond ([M26](mechanisms.md#m26-bond)). A status is bondable if and only if a [bond](#bonds) is attached to it.
    - `own_wages`: true if absent. Whether its holder receives their own wages.
    - `may_leave`: true if absent. Whether its holder may leave their rural unit, lord or master.
    - `passes_to_children`: true if absent. Whether it passes to children, or ends with its holder, so that a child takes the dimension's default.
- `quarters`: optional. The [kinds of quarter](#generation-and-findings) its holders may live in, each given once. It may name standalone quarters and quarters of foundation templates. Absent, they may live anywhere.
- `occupations`: optional. The occupations ([M30](mechanisms.md#m30-occupation-and-posts)) open to it, as `{"open": [...]}`, or closed to it, as `{"closed": [...]}`, each list naming at least one, each once. Absent, all are open.
- `offices`: optional. The offices ([M36](mechanisms.md#m36-office)) open or closed to it, written as its occupations are.
- `keys`: optional. The keys it gives, which levies, labour obligations, restrictions, distributions and exemptions read to find whom they apply to. Each has an `id` and a `rate`, optional, the rate at which the status bears the key, in thousandths, from 1 to 1000, 1000 if absent. A status that is exempt from something gives no key for it. A key is declared by the statuses that give it; a section that reads a key names one that a status gives.
- `body`: optional. The kind of actor ([M35](mechanisms.md#m35-corporate-actor)) of the body through which its levies and orders pass.

### Bonds

A bond is a relation in which a master, which is a household, an actor or an institutional household ([M34](mechanisms.md#m34-institutional-household)), holds a person's labour: slavery, service for a debt, a pledged member of a debtor's family, redeemable bondage. The ruleset declares kinds of bond, and each bond of a kind is a row of run state joining a person and a master. The person is a member of the master's household, or heads a household that lives apart, except that the people a rural unit gives under a bond live in the unit, by [the rule of rural units](upper-layers.md#rural-units). A person is never a good and has no stock or market price: a sale is an event at the price the bond gives.

Each bond is attached to a status, which a person under the bond holds in that status's dimension. A person who enters a bond takes its status, in place of the one they held in the dimension. How a person leaves a bond, whether by redemption, at the end of its term, by the master's will, at the master's death where the bond does not pass, or by a general act, is a [transition](#transitions), which also gives the status the person leaves it for. A bond is refused unless each way it ends has a transition out of its status that every person under it takes: one prompted by `term-end` for a term in years, by `redemption` for a term that is repaid, by `return` for a sale to the outside world from which some return, and by `master-death` for a bond the master may not bequeath. Such a transition has no `when`, no conditions and no share refused, and one prompted by `master-death` has no share below 1000, no limit to the master's children and no cap. Transitions with conditions may stand beside it, such as a manumission by will that frees some at once. Entering a bond is not a transition. A bond has:

- `id`;
- `status`: the status its persons hold, which is bondable. It is not its dimension's default, nor drawn at birth in its dimension, either of which a person would hold with no master.
- `entry`: the ways a person enters the bond, at least one, each kind given once, each an object whose `kind` is one of:
    - `purchase`: purchase from the outside world ([M23](mechanisms.md#m23-gateway-and-outside-market)), up to a yearly number that the scenario gives, with `gateways`, optional, the kinds of gateway ([Kinds of gateway](#kinds-of-gateway)) at which persons are bought, each given once, absent for any;
    - `birth`: birth to a mother under the bond, whose master the child then serves. A bond is entered by birth if and only if its status passes to children, and then its dimension takes a child's status from the mother, so that a child who takes the status at birth always has a master.
    - `sale`: sale by a household of a member, or of its head, at the `bind` step of its [recourse list](#recourse) ([M50](mechanisms.md#m50-recourse)), the price going to the household;
    - `pledge`: the pledge of a member of a debtor's household, or of the debtor, as the security of a loan ([M49](mechanisms.md#m49-security-and-default)), to serve the creditor in place of interest;
    - `default`: default on a loan ([M49](mechanisms.md#m49-security-and-default)), on which the creditor takes a member of the debtor's household, or the debtor, into service, by the `service` step of some [rule of default](#rules-of-default);
    - `sentence`: a sentence;
    - `captives`: captives delivered to an actor by a campaign ([M59](mechanisms.md#m59-campaign)).

  A `sale`, `pledge` or `default` has `who`, the members who may be sold, pledged or taken, at least one, each given once, each `head`, `spouse` or `child`. How often a household sells or pledges, a creditor takes, a court sentences or a campaign brings captives is the business of those mechanisms.
- `price`: optional. The price at which a person under the bond is sold, valued as a pledge, or redeemed:
    - `terms`: the [obligation terms](#obligation-terms) on which it is stated and paid, which are not in days of labour. The price is due on the day of the sale unless the terms say otherwise.
    - `sums`: at least one, tried in order, a person's price being the first whose conditions the person meets. Each has `sex`, optional, `female` or `male`; `age`, optional, bounds on the person's age in years, written as a class's [bounds](#classes) are; `occupation`, optional, the person's occupation ([M30](mechanisms.md#m30-occupation-and-posts)), for a skill the price reflects; and exactly one of `amount`, at least 1, in the unit of the terms' denomination, and `day_wages`, a multiple of the reference day wage of the person's [labour group](#labour-groups), in thousandths of a day wage, from 1 to 10,000,000, for terms in money. Every person a sum in day wages admits by sex and age falls in a labour group. Only the last sum has no condition, so that every person has a price, and none applies only where an earlier one also does, which would leave it unreachable: an earlier sum applies wherever a later one does if each condition the earlier gives, the later gives too, with the same sex or occupation, or with bounds on age that admit only ages the earlier's admit.

  A bond has a price if a person enters it by purchase or sale, the master may sell or pledge the person, the outside world buys, or the price is repaid to end it and a person enters it other than for a debt.
- `powers`: optional. What the master may do with the person, each given once: `sell` to another master; `bequeath`, so that the bond passes with the master's estate ([M41](mechanisms.md#m41-succession)); `pledge` as the security of a loan ([M49](mechanisms.md#m49-security-and-default)); and `hire-out`, the master taking the wage ([M31](mechanisms.md#m31-term-of-hire)), for a status that does not receive its own wages. Absent, the master may do none of these.
- `outside_sale`: optional. The sale of persons under the bond to the outside world, which pays the price under its terms at a gateway, where the person leaves the map. It has `gateways`, the kinds of gateway at which they are sold, at least one, each given once, and `returns`, optional, 0 if absent, the share in thousandths, at most 1000, of those sold out who are later redeemed by kin or return. Absent, the outside world does not buy.
- `term`: optional. How long the bond lasts, with at least one of `years`, at least 1, from the day the person enters it, and `repaid`, what the person or kin repay to end it: `price`, the price at which the person entered, or the debt for which they were pledged or taken, and `price-and-keep`, that and the cost of the person's keep since. With both, the bond ends at whichever comes first. Absent, the bond has no term.
- `joint`: optional, false if absent. Whether a group of households stands for the bond jointly, keeping a person under it in the master's service and replacing one who dies or is redeemed, a duty that passes to their descendants. Otherwise the person alone stands for it. Households stand jointly for a member they sold, so a joint bond is entered by sale.
- `fund`: optional, false if absent. Whether the master may grant the person a fund of money to manage, as a slave's peculium. Whether the person holds property is the status's flag.
- `apart`: optional. Whether the person may head a household that lives apart from the master's, and what that household gives the master: at least one of `takings`, a share of the takings of its work in thousandths, from 1 to 1000, and `labour`, a labour obligation ([M33](mechanisms.md#m33-labour-obligation)) by which it owes the master days, which owes days rather than a duty of keep and is owed to a household. Absent, the person lives in the master's household and eats as a member of it ([M29](mechanisms.md#m29-household-consumption)). Neither applies to [the people a rural unit gives](upper-layers.md#rural-units).

### Transitions

A transition moves a person from one status to another in the same dimension, alone or with the household, when something prompts it and under conditions, sometimes for a payment and sometimes leaving an obligation behind. It may set statuses in other dimensions at the same moment, so that two changes that the law made together, such as a slave freed formally becoming free and a citizen, cannot come apart under separate rates. A person enters a bond by one of the bond's ways of entry, which sets its status, so no transition leads to a bondable status. A transition has:

- `id`;
- `from`: the status the person leaves.
- `to`: the status the person takes, of the same dimension as `from` and not bondable.
- `also`: optional. Statuses the person takes at the same moment in other dimensions, none bondable, each in a dimension of its own other than that of `to`.
- `prompt`: what prompts it, an object whose `kind` is one of:
    - `rate`: a yearly rate among those who meet the conditions, with `rate`, the share who make the transition each year, in thousandths, from 1 to 1000;
    - `purchase`: a payment the household chooses to make, as a rung of its ladder of wants ([M28](mechanisms.md#m28-ladder-of-wants)), which names the transition. It has a `payment`.
    - `asset`: the household's acquiring an asset, at a rung of its ladder of wants that names the transition, as a Junian Latin at Rome became a citizen by building a house there. It has `asset`, the kind of asset, one of `land`, `house`, `building` (a new building, [M65](mechanisms.md#m65-private-building)), `rent-charge`, `office-share` and `loan` (a loan made); and at least one of `cost`, the least cost in base units of the money of account, at least 1, and `share`, the least cost as a share of the household's wealth before it acquires the asset. A least wealth is a condition of the transition.
    - `redemption`: repayment of what ends a [bond](#bonds) on `from`, as the bond's `term.repaid` gives, by the person or kin to the master. The bond fixes what is paid, so it has no `payment`.
    - `term-end`: the end of the years of a bond on `from`;
    - `return`: the return of a person sold to the outside world under a bond on `from`;
    - `served`: the end of a term served, with `service`, an object whose `kind` is `office`, an `office` ([M36](mechanisms.md#m36-office)); `hire`, a term of hire ([M31](mechanisms.md#m31-term-of-hire)) such as an apprenticeship, as `hire`; or `institution`, an institutional household ([M34](mechanisms.md#m34-institutional-household)) of the kind `institution`, such as a corps of the watch or an army; and `years`, optional, at least 1, the years served. Without `years`, the transition comes at the end of the term that the office or the term of hire gives, or at the person's discharge from the institutional household. It differs from `office-ended`, which follows the end of an office for any reason.
    - `establishment`: years running an establishment, with `establishment`, the kind of establishment ([M30](mechanisms.md#m30-occupation-and-posts)); `actor`, optional, the kind of actor for which it works, such as a ship that carries an actor's grain, absent if it may work for anyone; and `years`, at least 1;
    - `residence`: `days` of residence in a settlement, at least 1, such as the year and a day that freed a serf in a chartered town. The days are those the person has lived there without a break, from birth or arrival, whether or not the `when` held then. The prompt holds from the day they are complete for as long as the person stays, so a person who does not yet meet the `when` or another condition, such as a child too young, makes the transition on the first day that all are met. Where only a settlement of some standing ([M52](mechanisms.md#m52-standing)) allows the transition, its `when` names the standing.
    - `master-death`: the master's death, for a bondable `from`, with `share`, the share of the master's persons who make the transition, and `children`, optional, false if absent, whether only the master's children by a woman under the bond make it, with their mothers;
    - `marriage`: the person's marriage, with `spouse`, optional, statuses of which the spouse holds one, each given once, absent for any spouse, and `share`, the share of marriages that prompt it;
    - `default`: default by the person's household on a loan ([M49](mechanisms.md#m49-security-and-default)), with `loan`, optional, the [kind of loan](#kinds-of-loan) defaulted on, which households borrow under a rule of default, and any such kind if absent, resolved against `credit.json` by the final pass;
    - `sentence`: a sentence, with `share`, the share of sentences that prompt it;
    - `campaign`: service in a campaign ([M59](mechanisms.md#m59-campaign)), with `share`, the share of those who serve who make it, and `captives`, optional, at least 1, the least number of captives the person has taken in campaigns in all, for a rank won by deeds as at Tenochtitlan, absent if service alone prompts it;
    - `competition`: a competition among those who meet the conditions, which are those who may enter, such as an examination for office. It has `on`, a [date expression](#date-expressions) for the days on which it is held, which is not counted from the start of an obligation; `passes`, at least 1, the number of entrants who pass each time it is held; and `prepared`, optional, above 1000, the weight of an entrant whose household has reached a rung of its ladder of wants that prepares the transition, such as schooling, against 1000 for one whose household has not. Absent, every entrant has the same chance.
    - `grant`: a grant by an actor, with `actor`, the kind of actor ([M35](mechanisms.md#m35-corporate-actor)) that grants it, and `rate`, optional, the yearly share of those who meet the conditions to whom it is granted, absent when it is granted by command;
    - `act`: a general act, with exactly one of `on`, a `switch` and its `values`, written and checked as a [condition](#conditions) is, under which it moves everyone who holds `from` when the switch takes one of the values; and `remission`, an [act of remission](#acts-of-remission) of `credit.json` that releases a bond on `from`, under which it moves those who entered the bond for a debt, resolved by the final pass;
    - `wealth-lost`: the household's wealth falling `below` a threshold, in base units of the money of account;
    - `office-ended`: the end of the person's term in an `office` ([M36](mechanisms.md#m36-office));
    - `occupation-taken`: the person taking up one of `occupations` ([M30](mechanisms.md#m30-occupation-and-posts)), at least one, each given once, which the status forbids on pain of losing it.

  Each `share` is in thousandths, from 1 to 1000, and, but for an asset's, 1000 if absent. How often a master dies, a household defaults, a court sentences or a campaign is fought is the business of those mechanisms, and when a household acquires an asset is the business of its ladder of wants.
- `when`: optional. A [condition](#conditions) on a switch under which the transition is present.
- The conditions, each optional, all of which a person meets:
    - `age`: bounds on the person's age in years.
    - `master_age`: bounds on the master's age in years, for a bondable `from`.
    - `wealth`: bounds on the wealth of the person's household, in base units of the money of account.
    - `statuses`: statuses of other dimensions than that of `from`, each given once. In each dimension that one of them is of, the person holds one of them.
    - `cap`: the most persons one master may free at death, for a transition prompted by `master-death`, with at least one of `bands` and `most`. The bands are in rising order of `at_least`, the number of persons the master holds under bonds, at least 1, each with the `share` of them the master may free, in thousandths, from 1 to 1000; a master who holds fewer than the first band's number is not limited. `most`, at least 1, is the most whatever the band.
    - `refused`: the share of cases refused, in thousandths, from 1 to 999, such as a manumission that a council does not approve.

  Bounds are written as a class's [bounds](#classes) are.
- `payment`: optional. What is paid for the transition:
    - `terms`: the [obligation terms](#obligation-terms) on which it is stated and paid, which are not in days of labour;
    - `amount`: at least 1, in the unit of the terms' denomination;
    - `payer`: `person`, from their own property or fund, so `from` holds property or a bond on it gives a fund; `household`, the person's household; or `master`, for a bondable `from`;
    - `payee`: an object whose `kind` is `master`, the former master, for a bondable `from` and a payer other than the master; `body`, the body of the status `to`, which has one; or `fund`, a `fund`, by its kind ([M37](mechanisms.md#m37-fund)), of an `actor`, by its kind;
    - `yearly`: optional, at least 1. For a status an actor sells, so for a `purchase` paid to a body or a fund, the most it sells in a year. Absent, there is no limit.

  A tax on a transition, such as Rome's tax on manumission, is a levy ([M42](mechanisms.md#m42-levy)) on it, not its payment.
- The consequences, each optional:
    - `household`: false if absent. Whether the members of the person's household who hold `from` follow the person, as a household's head is ennobled with it. A person who holds a bondable `from` lives in the master's household, or in [the rural unit that gives them](upper-layers.md#rural-units), so the household does not follow.
    - `moves`: where the person goes, an object whose `kind` is `household`, to form a household of their own, with `share`, the share who do, the rest staying; or `institution`, into an institutional household ([M34](mechanisms.md#m34-institutional-household)) of the kind `institution`. Absent, the person stays in the household, as a dependant where it is a former master's. A transition whose household follows has no `moves`.
    - `labour`: optional. A list of the labour obligations ([M33](mechanisms.md#m33-labour-obligation)) the transition creates, such as a freed person's days of work for the patron, each of which arises from a transition. Each is owed only by a person of the labour group whose days it is of, so that a transition which names one in a man's days and one in a woman's has a freedman owe the first and a freedwoman the second, and a person of neither group owes nothing. No two are in days of the same labour group. A labour obligation to keep an animal, which is of no labour group, is owed by everyone the transition applies to, so no other is named beside it.
    - `grant`: the [grant](#grants) of land made to the person ([M40](mechanisms.md#m40-transfer-of-a-holding)), as to a warrior for deeds, a grant without an occasion of its own, whose tenure is open to the statuses the transition gives. Every status the transition gives holds property, and so does `from` where the transition lapses.
    - `keep`: false if absent. Whether the person owes the former master keep for the master's life, for a bondable `from`.
    - `passes`: how far the statuses the transition gives pass to children, where that differs from their own flags: `once`, to the person's children and not to theirs, or `always`, to every descendant, which needs some status the transition gives that does not pass of itself. Absent, as each status's flag says.
    - `lapses`: the years, at least 1, after which the statuses the transition gives lapse and the person holds `from` again. A transition from a bondable status does not lapse, since the person would hold it again with no bond.

### Classes

A class is a household's social standing, which governs its dwelling, consumption and make-up. Resident dependants take the class of the household that keeps them. The classes are listed in order of precedence, highest first, which is kept apart from income and wealth: a poor knight may take precedence over a richer merchant. A class has:

- `id`;
- `statuses`: optional. The statuses it sits within, each given once. In each dimension that one of them is of, a household's head holds one of them for the household to be in the class. Absent, the class is open to every status.
- `grades`: optional. The grades within the class, highest first, each with an `id` and `by`, what places a household in it, an object whose `kind` is one of `status`, a `status` its head holds, such as a rank; `office`, an `office` ([M36](mechanisms.md#m36-office)) a member holds; and `occupation`, a `grade` of its head's `occupation` ([M30](mechanisms.md#m30-occupation-and-posts)). A household takes the first grade whose condition it meets. A grade without `by` takes every household of the class not in an earlier grade, so only the last may lack one, and no grade has the same condition as an earlier one, which would leave it unreachable. A grade's status, like a test's, is among the class's statuses of its dimension where the class names any. A household that meets no grade has none.
- `by_birth`: optional, false if absent. Whether a household takes the class by birth, from its parents, and leaves it only by a status transition or by losing and regaining a place. Otherwise the class is defined by its tests, which are tried yearly from the highest precedence down, among the classes the household's status allows. A widow who carries on a craft or holding keeps its class.
- `tests`: the tests that define the class, at least one, given if and only if it is not taken by birth. A household that meets any one of them meets the class. A test has one or more conditions, all of which a household meets:
    - `statuses`: statuses, each given once, of which the head holds one. Where the class sits within statuses of the same dimension, each is one of them. A status here places a household in the class whatever its wealth.
    - `occupations`: occupations, each given once, of which the head follows one.
    - `tenure`: a holding under a [tenure](#tenures) `tenure`, open to households, with `area`, optional, its bounds in square metres.
    - `wealth`: bounds on the household's wealth, in base units of the money of account.
    - `idle`: optional, false if absent. Whether the head has no occupation and the household holds nothing, apart from a home that it rents. A test that is idle gives no occupations or tenure.

  Bounds have `at_least`, the least value that meets them, and `below`, a value above every value that meets them. At least one is given, and if both are, the first is below the second. Wealth may be below nothing, since it is reckoned net of debts.
- `dependants`: optional. The dependants its households keep, each with exactly one of `hire`, a term of hire ([M31](mechanisms.md#m31-term-of-hire)), and `bond`, a declared [bond](#bonds), by which they are kept, each given once in the class; `number`, the number a household keeps, at least 1; and `cap`, optional, the most a household may keep, at least the number.
- `dwellings`: optional. The dwellings it seeks, in order, each a `building_type` and a `share` of one, a declared dwelling share, each pair given once; and `by_grant`, optional, false if absent, whether a household has the dwelling only by grant or with an office, as a palace is, so that none moves to it by its wealth. Absent, its households seek no dwelling of their own.
- `ladder`: optional. Its [ladder of wants](#ladders-of-wants). A grade may have a `ladder` of its own, which its households spend by in place of the class's. Every household of a class has a ladder, so a class without one has grades that all have one, the last without a condition.
- `staple`: optional. The form in which it takes its staple ([M29](mechanisms.md#m29-household-consumption)): a member of a need that its households buy and work at home, with another member that they buy ready in its place when they lack the hours for the home recipe ([M32](mechanisms.md#m32-labour-budget)), as a household that grinds and bakes its own grain buys bread in a busy season. It has `need`, a need declared in [`goods.json`](#needs); `good`, the member that its households buy; `recipe`, a recipe declared in [`production.json`](#recipes), worked in a household, that takes the good as an input; and `fallback`, another member of the need. Absent, its households take the need's members in their order of preference and work none of them at home, as a class does that takes its staple as flour, bread or cooked food.
- `balance`: optional. The money, in base units of the money of account, at least 1, that a row of its households in a rural unit holds, above which it buys the city's manufactures on the city's markets by its ladder ([M29](mechanisms.md#m29-household-consumption)). Absent, a row holds nothing back.
- `wealth_band`: the [band of wealth](#bands-of-wealth) that its households typically fall in, given if and only if the section declares bands.
- `richer_bands`: optional. The richer bands that its households have from a stated wealth, poorest first, so that an artisan who prospers can want a better house and stay an artisan. Each has `band`, a declared band richer than the class's own and than the one before it; and `at_least`, the least wealth of a household in the band, in base units of the money of account, net of its debts, at least 1 and more than that of the one before it. A household has the last of the bands whose wealth it reaches, or else the class's own. Its band is set yearly, with the tests of class. Absent, every household of the class has the class's band.

An institutional household ([M34](mechanisms.md#m34-institutional-household)) has no class.

### Ladders of wants

A ladder of wants ([M28](mechanisms.md#m28-ladder-of-wants)) is the ordered list of rungs on which a household spends as far as its money goes, lowest first. When its income falls or prices rise it gives up the highest rung first. A ladder has:

- `rungs`: at least one, lowest first, each with:
    - `id`, unique in the ladder;
    - `want`: what the household spends on at the rung, so that the money reaches an establishment, a household, an actor or the outside world, an object whose `kind` is one of:
        - `need`: a `need` declared in [`goods.json`](#needs), with `quantity`, at least 1, in thousandths of a unit of the need for each adult-male equivalent a day, and `share`, optional, from 1 to 1000 and 1000 if absent, the share in thousandths of the period's spending money that the household gives the need before it takes a cheaper member ([M11](mechanisms.md#m11-need));
        - `good`: a `good` or flow good declared in [`goods.json`](#goods), with `quantity`, at least 1, a year, in thousandths of its SI unit or in items;
        - `dwelling`: a step of dwelling, one of the class's dwellings, by `building_type` and `share`, and not one that a household has only by grant;
        - `dependant`: a dependant kept, one of the class's dependants, by exactly one of `hire` and `bond`, written as the class's dependant is;
        - `asset`: an asset of the kind `asset`, one of the kinds that a transition's `asset` prompt names, toward which the rung puts `amount`, at least 1, in base units of the money of account a year, with `transitions`, optional, the transitions prompted by acquiring an asset of the kind that acquiring one at the rung prompts, each given once. At a rung for a `house`, a household puts money aside only while its home does not suit it ([M62](mechanisms.md#m62-movement-of-persons-and-households)). Once its home suits it, what it has put aside there is money to spend like any other. Money put aside at a rung for a `building` goes to a home of the household's own first, where it builds one ([Private building](#private-building)), and then to a building to let;
        - `purchase`: the payment that buys a `transition` prompted by `purchase`, such as a rank or a freedom, whose payment the transition gives. The transition is from a status that a household of the class may hold.
        - `premium`: the premium paid to put a member to a term of hire ([M31](mechanisms.md#m31-term-of-hire)), such as an apprenticeship, with `hire`, the term of hire, which gives the premium;
        - `gift`: a [gift](#gifts-and-offerings) of the kind `gift`, one given at a rung, with `amount`, at least 1, in base units of the money of account a year;
        - `dues`: dues to a body ([M35](mechanisms.md#m35-corporate-actor)) of the kind of actor `actor`, with `amount`, at least 1, in base units of the money of account a year, paid into the body's [fund](#funds) whose `revenues` name `dues`;
        - `marriage`: the payment the household makes to a bride's household at a son's marriage, which the [rule of succession](#succession) for its estate gives, as a bride-price was.

      A need, a good, an asset, a gift or dues may be given at more than one rung, as more bread for a household that can afford it, but a dwelling, a dependant, a purchase, a premium or a payment at a marriage is given at one.
    - `marks`: optional. The marks of the calendar on which the rung applies, each given once, such as a feast. Absent, it always applies.
    - `obligatory`: optional. Those who must meet the rung before any other, such as the attendants and arms a rank prescribes, each given once, each an object whose `kind` is `status`, households whose head holds a `status` that the class allows, or `grade`, households of a `grade` of the class.
    - `prepares`: optional. The transitions prompted by a `competition` with a weight for the prepared that the rung prepares for, such as schooling, each given once. An entrant whose household has reached the rung has the competition's weight.
- `protected`: optional. The rung up to which consumption is protected before rent, dues and levies are paid ([M42](mechanisms.md#m42-levy)). Absent, none is.
- `withhold`: optional. The rung at which a household offers no more day labour ([M32](mechanisms.md#m32-labour-budget)). Absent, it never stops.
- `renewal`: optional. The mark on which stated durables are written off and bought again, as at the end of a cycle of years, with `mark`, a mark of the calendar, and `rungs`, at least one, each given once, rungs of goods that are not flow goods, whose goods go from the household's stock to the consumption account on the mark.
- `surplus`: optional, `hold` if absent. What a household does with money beyond the top rung: `hold` it or `lend` it ([M48](mechanisms.md#m48-loan)).

A rung that buys, prompts or prepares a transition names it, and a transition does not name a rung. So a transition prompted by `purchase` is refused unless a `purchase` rung names it, one prompted by `asset` unless an `asset` rung of its kind names it, and a `competition` with a weight for the prepared unless a rung prepares for it.

### Household consumption

A household consumes each day the quantities its ladder gives, scaled by its members' ages and sexes, and takes them first from its own stock, which holds its harvest, shares and receipts in kind, and then from its market ([M29](mechanisms.md#m29-household-consumption)). That order is the same in every ruleset. A resident dependant takes the class of the household that keeps them and eats as a member of it, and so does a person under a bond who lives in the master's household. One whom a rural unit gives eats [in the unit](upper-layers.md#rural-units). A shortfall is recorded as hunger or cold, in adult-equivalent days. A class's form of staple and the balance of its rows in rural units are given with the [class](#classes).

The `scale` gives the fraction of an adult man's consumption that a person consumes, as bands, at least one, tried in order, a person's fraction being the first whose conditions the person meets. Each has `sex`, optional, `female` or `male`; `age`, optional, bounds on the person's age in years, written as a class's [bounds](#classes) are; and `share`, at least 1, in thousandths. Only the last band has no condition, so that every person is scaled, and none applies only where an earlier one also does, the conditions being compared as a bond's price's sums' are.

### Dwelling shares

A dwelling share is a share of a structure that a dwelling may be: a whole house, a floor, a room or a bed in a lodging house. A class seeks dwellings by building type and share, rent is set by them ([M42](mechanisms.md#m42-levy)), and the city document's dwellings name one ([upper-layers.md](upper-layers.md#dwellings)). Each has an `id`, and they are listed from the largest share down to the smallest. The first is the whole of a building.

A share may have `by_night`, optional, false if absent, for a share let by the night, as a bed in a lodging house is. It needs a [tenure](#tenures) by the night that is open to households. A dwelling of the share is let only under such a tenure, and its rent for a year is a night's rent for each night of the year. A dwelling of any other share is let only under other tenures.

A share may have `floor_per_person`, optional, the least floor area for each person who lives in a dwelling of the share, in square metres, at least 1. A dwelling holds as many people as its [floor area](upper-layers.md#dwellings) divided by this, rounded down, and never fewer than one. Absent, it holds any number. A share let by the night usually has no limit, since a dwelling of it is one household's place in a shared house, and those who sleep there share what room there is. The limit decides who moves in and which homes suit a household ([M62](mechanisms.md#m62-movement-of-persons-and-households)), and puts nobody out.

### Bands of wealth

A band of wealth, such as `poor` or `rich`, stands for the wealth of those a building was built for. A [tileset](tileset.md#finishes) weights its finishes and grades by band. Each band has only an `id`, and they are listed from the poorest up.

Each class names the band that its households typically fall in and may name richer bands for those that prosper. A [kind of actor](#kinds-of-actor) may name one for the buildings that its actors hold. A class's band is separate from its precedence, since a class may rank above a richer one, and from any household's own wealth, which changes from day to day. Bands decide how buildings look, which homes suit a household ([M62](mechanisms.md#m62-movement-of-persons-and-households)) and what is built when homes are short ([M65](mechanisms.md#m65-private-building)).

A building has one band, set when it is built and kept for as long as it stands. A household that grows richer or poorer does not change its house: it moves to one that suits it, or builds one, on an empty lot or in place of a building that it buys and clears. The band is the first of these that applies when the building is built:

- One or more households live in it: the band with the most dwelling floor area among them, or the poorer band on a tie, whoever holds the building. An institutional household has the band of its keeper. So a house that a lordship lets to labourers is poor, and so is a Roman insula with shopkeepers below and more floor area of labourers above.
- Nobody lives in it: the band of the actor or household that holds it, so a mill follows its lord and a temple its town.

A building of the city document is taken to have been built for those it houses at the start. When no ordinary household has a home yet, its band comes from the document as [queries.md](queries.md#bands-of-wealth) describes.

A building to which neither gives a band has none, and the tileset's ordinary weights apply.

### Checks

Loading checks the section in this order, and reports the first failure, naming the field:

- Each status: its dimension is declared; it is bondable only if a bond is attached to it; it gives no kind of quarter twice; its open or closed occupations and offices name at least one, none twice; and the rate of each key is from 1 to 1000.
- The dimensions: there are at most six. Each dimension's default is a status of the dimension, and a drawn birth names at least one status, each of the dimension, none twice, with a share of at least 1, the shares coming to 1000, and an age of at least 1.
- Each bond: its status is declared and bondable, is not its dimension's default and is not drawn at birth; it is entered by birth if and only if its status passes to children, and then its dimension takes a child's status from the mother; it has a way of entry, no kind given twice, each list of members naming at least one, none twice, and no gateway of a purchase given twice; it has a price where one is needed, whose terms check as [obligation terms](#obligation-terms) do and are not in days of labour, and whose sums are at least one, only the last without a condition, each with age bounds that give a bound and admit a value, none applying only where an earlier one also does, and each with exactly one of an amount, at least 1, and day wages, from 1 to 10,000,000 and only for terms in money; it gives no power twice, and hires out only a person whose status does not receive its own wages; a sale to the outside world names at least one gateway, none twice, and returns at most 1000; a term gives years or repayment, and years of at least 1; a joint bond is entered by sale; a household apart gives takings or labour, and takings from 1 to 1000; and a transition from its status is prompted by `term-end` where it has a term in years, by `redemption` where it is repaid, by `return` where some of those sold to the outside world return, and by `master-death` where the master may not bequeath, each one that every person under it takes.
- Each dwelling share: its floor area for each person is at least 1.
- Each class: its statuses are declared, none twice; only the last grade lacks a condition, no grade's condition is an earlier grade's, and a grade's status is declared and, where the class names statuses of its dimension, one of them; it has tests if and only if it is not taken by birth; each test gives a condition, its statuses are declared, none twice, and each is among the class's statuses of its dimension where the class names any, its occupations are given once each, an idle test gives no occupations or tenure, and its bounds give a bound and admit a value; each dependant is kept by a term of hire or a bond and not both, given once, with a number of at least 1, a cap of at least the number and a declared bond; and each dwelling's share is declared and no dwelling is given twice, whether or not it is by grant; it names a declared band of wealth if any are declared, and none otherwise; and each of its richer bands is declared, richer than the class's and than the one before it, and from a wealth of at least 1 and above that of the one before it.
- Each transition: `from` and `to` are declared, differ and are of one dimension, and `to` is not bondable; each status it also gives is declared, not bondable, and of a dimension that no other status it gives is of; a rate or share of its prompt is from 1 to 1000, and its years, days, captives and passes are at least 1; an `asset` gives a cost or a share, and a cost of at least 1; a `competition`'s days check as a date expression that is not an obligation's does, the crops of their harvest anchors are declared in `production.json`, and its weight for the prepared is above 1000; a `redemption`, `term-end` or `return` has a bond on `from` that ends so, and a redemption has no payment; a `master-death` is from a bondable status; a marriage's spouse statuses are declared, none twice; an act has exactly one of a switch and an act of remission, and its switch and values check as a condition's do; an `occupation-taken` names at least one occupation, none twice; a `purchase` has a payment; its condition `when` checks; its bounds give a bound and admit a value, and a master's age is for a bondable `from`; its statuses are declared, none twice, none of the dimension of `from`; a cap is for a `master-death`, gives bands or a most, and its bands rise from at least 1, with shares from 1 to 1000 and a most of at least 1; a share refused is from 1 to 999; a payment's terms check as obligation terms do and are not in days of labour, its amount is at least 1, a master pays or is paid only for a bondable `from` and does not pay itself, the person pays only where `from` holds property or a bond on it gives a fund, a body is paid only where `to` has one, and a yearly number, of at least 1, is only for a purchase not paid to the master; a transition whose household follows is not from a bondable status and does not move the person, and a share of those who move is from 1 to 1000; keep is owed only from a bondable status; `passes` is not `always` where every status it gives passes of itself; a lapse is at least 1 year and not from a bondable status; and land is granted only where every status the transition gives holds property, and `from` too where the transition lapses.
- Each class's ladders, its own and then its grades': every household of the class has a ladder; a ladder has a rung; each rung's need, good and marks are declared, its quantities are at least 1, a need's share is from 1 to 1000, and an amount is at least 1; a dwelling or dependant is one of the class's, a dwelling is not one had only by grant, and a dependant is kept by a term of hire or a bond and not both; an asset's transitions are declared, none twice, each prompted by acquiring an asset of the rung's kind; a purchase's transition is declared, prompted by `purchase` and from a status the class allows; no dwelling, dependant, purchase or premium is given at two rungs; its obligatory statuses and grades are given once, the statuses declared and allowed by the class and the grades the class's; the transitions it prepares for are declared, none twice, each a competition with a weight for the prepared; the protected rung and the rung at which labour is withheld are rungs of the ladder; and a renewal's mark is declared and its rungs are at least one, none twice, each a rung of the ladder for a good that is not a flow good. Then the class's staple: its need is declared, its good and fallback are different members of the need, and its recipe is declared, worked in a household and takes the good; and its balance is at least 1.
- Each transition prompted by `purchase` is named by a `purchase` rung, each prompted by `asset` by an `asset` rung, and each `competition` with a weight for the prepared by a rung that prepares for it.
- The scale: it has a band, only its last band has no condition, its age bounds give a bound and admit a value, no band applies only where an earlier one also does, and each share is at least 1.

The final pass resolves the kinds of quarter that statuses name against the [quarters](#generation-and-findings) in `generation.json`. The building types of the dwellings that classes seek are resolved against [`settlements.json`](#settlements-and-works) by the final pass described under [References between sections](#references-between-sections), each divided into dwellings of the share the class seeks. The tenures of the holdings that classes' tests require, the tenure by the night that a dwelling share let by the night needs, and the grants that transitions give are resolved against [`holdings.json`](#holdings) by the final pass described under [References between sections](#references-between-sections). The kinds of gateway at which persons are bought and sold, and the kinds of store that those terms deliver to, are resolved against `markets.json` by the final pass described under [References between sections](#references-between-sections), and the occupations, the grades of occupations, the kinds of establishment, the terms of hire, the labour obligations and the kinds of institutional household that the section names, the obligation of a household apart owing days and being owed to a household and one a transition creates arising from a transition, and the labour groups of the persons a price in day wages is for, are resolved against [`work.json`](#work) by the same pass. The kinds of actor that the section names, of the bodies of statuses, each of which has members, of transitions' prompts and payments, and of the bodies whose dues rungs of ladders of wants pay, each of which households join by choice, are resolved against [`actors.json`](#corporate-actors) by the same pass. So are the funds that receive transitions' payments, and the funds at which claims under the terms of a bond's price or a transition's payment are redeemed, each of which some kind of actor declares. So are the offices that the section names: those open or closed to statuses, those whose holders' households a class's grades place, and those whose end prompts a transition, none of them held for life, and each of which, where a transition at the end of a term served gives no years, is held for a term that ends. The goods, rate tables and reckoning units that those terms name, and the needs and goods that ladders of wants and staples name, are checked against the sections of goods and of money directly, the marks that rungs and renewals name against the calendar, and the crops that transitions name and the recipes of staples against the section of production, since those are checked before this one. The kinds of gift that `gift` rungs name are resolved against [`levies.json`](#levies-and-transfers) by the same pass, each declared and given at a rung. A class with a ladder that lends its surplus, or that has an `asset` rung for a `loan`, needs a kind of loan in [`credit.json`](#credit-and-deficit) that its households lend under, which the same pass checks.

## Work

`work.json` holds the section of work:

- `labour_groups`: the labour groups ([M32](mechanisms.md#m32-labour-budget)), at least one.
- `occupations`: optional. The occupations ([M30](mechanisms.md#m30-occupation-and-posts)).
- `terms_of_hire`: optional. The terms of hire ([M31](mechanisms.md#m31-term-of-hire)).
- `establishments`: optional. The kinds of establishment ([M30](mechanisms.md#m30-occupation-and-posts)).
- `labour_budget`: optional. The rest of the [labour budget](#labour-budget) ([M32](mechanisms.md#m32-labour-budget)).
- `labour_obligations`: optional. The [labour obligations](#labour-obligations) ([M33](mechanisms.md#m33-labour-obligation)).
- `institutional_households`: optional. The [kinds of institutional household](#kinds-of-institutional-household) ([M34](mechanisms.md#m34-institutional-household)).

Loading checks the section after the section of society: labour groups first, then occupations, which name labour groups, then terms of hire, which name occupations, then kinds of establishment, whose posts name occupations and are checked against the recipes of `production.json` worked at them, then the labour budget, which names terms of hire, then labour obligations, which name labour groups, kinds of establishment, goods, marks, and the keys, statuses, classes and transitions of `society.json`, then kinds of institutional household, which name labour groups, occupations, terms of hire, kinds of establishment, goods, marks, and the statuses, classes, transitions and kinds of bond of `society.json`. Only a term of hire's legal maximum, a labour obligation's condition, amount and terms, and the places of a kind of institutional household and the condition and rate of its recruitment depend on a switch: the labour groups fix the accounts ([What cannot vary](#what-cannot-vary)), and what an occupation or a kind of establishment is does not change with a switch. The code is in `crates/tenure-core/src/ruleset/work.rs`, that of terms of hire in `work/hire.rs` beside it, that of labour obligations in `work/labour.rs`, and that of kinds of institutional household in `work/institution.rs`.

```json
{
  "labour_groups": [
    { "id": "man", "sex": "male", "age": { "at_least": 14 }, "share": 1000, "day_wage": { "value": 2400, "note": "two sous" } },
    { "id": "woman", "sex": "female", "age": { "at_least": 14 }, "share": 1000, "day_wage": 1200 },
    { "id": "boy", "sex": "male", "age": { "at_least": 7, "below": 14 }, "share": 500, "day_wage": 600 },
    { "id": "girl", "sex": "female", "age": { "at_least": 7, "below": 14 }, "share": 500, "day_wage": 600 }
  ],
  "occupations": [
    {
      "id": "baker",
      "groups": ["man", "woman", "boy"],
      "body": "bakers-guild",
      "grades": [
        { "id": "apprentice" },
        { "id": "journeyman", "rise": { "years": 4 } },
        { "id": "master", "rise": { "years": 3, "fee": 4800, "capital": 48000, "vacancy": true } }
      ]
    },
    { "id": "brewer" },
    { "id": "draper", "body": "drapers-guild" },
    { "id": "servant" },
    { "id": "weaver", "groups": ["man", "woman"] }
  ],
  "terms_of_hire": [
    {
      "id": "apprenticeship",
      "occupation": "baker",
      "period": { "kind": "term", "length": { "kind": "years", "years": 4 } },
      "keep": "resident",
      "premium": { "amount": 4800, "years": 1 },
      "may_leave": false
    },
    {
      "id": "journeyman-by-the-day",
      "occupation": "baker",
      "period": { "kind": "day" },
      "pay": {
        "terms": { "denomination": { "kind": "money" } },
        "rates": [{ "season": "harvest-time", "amount": 3000 }, { "amount": 2400 }]
      },
      "keep": "table",
      "maximum": { "when": { "switch": "statute", "values": ["enacted"] }, "amount": 2400, "share": 600 }
    },
    { "id": "brewer-by-the-day", "occupation": "brewer", "period": { "kind": "day" }, "pay": { "terms": { "denomination": { "kind": "money" } }, "rates": [{ "amount": 2400 }] } },
    { "id": "weaving", "occupation": "weaver", "period": { "kind": "piece" }, "pay": { "terms": { "denomination": { "kind": "money" } }, "rates": [{ "amount": 12000 }] } },
    {
      "id": "servant-by-year",
      "occupation": "servant",
      "period": { "kind": "term", "length": { "kind": "marks", "from": "michaelmas", "to": "michaelmas" } },
      "pay": { "terms": { "denomination": { "kind": "money" } }, "rates": [{ "amount": 400 }], "paid": { "kind": "mark", "mark": "michaelmas" } },
      "keep": "resident",
      "advance": { "share": 250, "to": "parents" }
    }
  ],
  "establishments": [
    {
      "id": "bakery",
      "working_capital": 2,
      "posts": [{ "occupation": "baker", "number": { "kind": "fixed", "count": 3 }, "sources": ["household", "hire"] }]
    },
    {
      "id": "brewery",
      "working_capital": 6,
      "posts": [{ "occupation": "brewer", "number": { "kind": "output", "most": 4 }, "sources": ["household", "hire"] }]
    },
    {
      "id": "drapery",
      "working_capital": 12,
      "posts": [
        { "occupation": "draper", "number": { "kind": "fixed", "count": 1 }, "sources": ["household"] },
        { "occupation": "weaver", "number": { "kind": "fixed", "count": 6 }, "at": "home", "sources": ["hire"] }
      ]
    }
  ],
  "labour_budget": {
    "compelled": { "classes": ["labourer"], "hire": ["servant-by-year"] },
    "harvest": { "share": 300, "distance": 10000, "season": "harvest-time" },
    "leaving_home": [
      { "class": "labourer", "sex": "male", "share": 400, "age": 12, "hire": "apprenticeship" },
      { "class": "poor", "sex": "female", "share": 500, "age": 14, "hire": "servant-by-year" }
    ],
    "rural": ["crops", "dues", "carriage", "craft", "hire"]
  },
  "labour_obligations": [
    {
      "id": "watch",
      "source": { "kind": "status", "key": "watch" },
      "base": { "kind": "person" },
      "creditor": { "kind": "actor", "actor_kind": "commune" },
      "use": { "kind": "office", "office": "watch" },
      "amount": { "kind": "turn", "days": 1, "every": 21 },
      "terms": {
        "denomination": { "kind": "labour", "group": "man" },
        "settlement": { "media": [{ "denomination": { "kind": "money" }, "rate": { "kind": "day-rate", "wage_factor": 500 } }], "chosen_by": "payer" }
      },
      "substitute": true,
      "proceeds_hire": true
    },
    {
      "id": "boon-ploughing",
      "source": { "kind": "holding", "tenure": "villeinage" },
      "base": { "kind": "capital", "good": "ox" },
      "creditor": { "kind": "actor", "actor_kind": "manor" },
      "use": { "kind": "holding" },
      "amount": { "kind": "yearly", "days": 3000 },
      "with": [{ "good": "ox", "number": 2 }],
      "calls": { "season": "harvest-time" },
      "exemptions": [{ "by": { "kind": "household", "members": { "below": 1 } } }],
      "terms": { "denomination": { "kind": "labour", "group": "man" } },
      "during": { "kind": "ration", "goods": [{ "good": "bread", "quantity": 2 }] },
      "default": { "kind": "forfeit" }
    }
  ],
  "institutional_households": [
    {
      "id": "garrison",
      "keeper": "crown",
      "building": "castle",
      "places": { "kind": "fixed", "count": 40 },
      "members": { "groups": ["man"] },
      "animals": [{ "good": "horse", "heads": 250 }],
      "admission": [
        {
          "kind": "recruitment",
          "rate": { "switch": "war", "values": { "declared": 20 }, "default": 5 },
          "age": { "at_least": 16, "below": 40 },
          "bounty": 2400
        }
      ],
      "stay": { "kind": "term", "years": 6 },
      "exit": { "to": { "kind": "household" }, "bounty": 4800 },
      "support": {
        "rations": [{ "group": "man", "goods": [{ "good": "bread", "quantity": 2 }] }],
        "pay": ["soldier-by-the-year"],
        "supply": [{ "kind": "market" }, { "kind": "stores" }]
      },
      "work": { "occupations": ["soldier"], "assign": true },
      "presence": {
        "schedule": { "kind": "cycle", "every": 2 },
        "standing": 250,
        "lodging": [{ "kind": "keeper" }, { "kind": "hosts", "class": "artisan", "persons": 2, "days": 60 }],
        "funding": { "kind": "remittance", "remittance": "exchequer" }
      }
    }
  ]
}
```

### Labour groups

A labour group is a band of sex and age within which hours are interchangeable. A household's hours are divided among the claims on them by group ([M32](mechanisms.md#m32-labour-budget)), and the recipes of households and rural units, crops, herds and conversions of land state their labour by group. A ruleset that makes no distinction of sex or age declares one group. A labour group has:

- `id`;
- `sex`: optional, `female` or `male`. Absent, the group has persons of both sexes.
- `age`: optional. Bounds on the age in years of the persons in the group, written as a class's [bounds](#classes) are. Absent, the group has persons of every age.
- `share`: the share of an adult's working day ([M2](mechanisms.md#m2-working-time)) that a person of the group can work, in thousandths, from 1 to 1000.
- `day_wage`: the reference day wage, in base units of the money of account, at least 1 and less than 2³¹, the highest price the simulation holds. It values a day of the group's labour owed or claimed, as a household's wealth counts it ([Terms](mechanisms.md#terms)) and a [day rate](#conversions) given as a share of it converts it.

No person falls in two groups: two groups whose sexes are the same, or either of which has none, have ages that do not overlap.

### Occupations

An occupation is a kind of work. Which statuses may follow it is the statuses' own, given as their open and closed [occupations](#statuses). An occupation has:

- `id`;
- `groups`: optional. The labour groups that may follow it, each given once. Absent, every group may.
- `body`: optional. The kind of actor ([M35](mechanisms.md#m35-corporate-actor)) of the body, such as a guild, whose membership practising it requires. Its members are the practitioners of occupations, this one among them. Absent, it requires none.
- `grades`: optional. The grades of the occupation, lowest first, such as apprentice, journeyman and master, each with an `id` and, for every grade but the first, `rise`. A person enters the occupation at the first grade. `rise` is what a person needs to rise to the grade from the grade below, every condition given, at least one:
    - `years`: optional. The years served in the grade below, at least 1.
    - `fee`: optional. A fee in base units of the money of account, at least 1, paid by the person's household to the body, for an occupation that requires one.
    - `capital`: optional. The least wealth of the person's household, in base units of the money of account, at least 1, as the capital to set up on its own account.
    - `vacancy`: optional, false if absent. Whether the person needs a vacant place among the body's places in the grade, for an occupation that requires a body.

A class's grade may place a household by a grade of its head's occupation ([Classes](#classes)).

### Terms of hire

A term of hire is the contract under which a person works for another's establishment, household or office and is paid. Each is attached to an occupation, and an occupation may have several, as a baker may be hired by the day or bound apprentice. A post filled by hire takes its workers on the terms of its occupation, so an occupation with such a post has at least one. A ration or a place at table given for holding a post is pay; anything given otherwise is a distribution ([M46](mechanisms.md#m46-distribution)). A term of hire has:

- `id`;
- `occupation`: the occupation it hires for.
- `period`: how long the worker is hired for, an object whose `kind` is one of:
    - `day`: by the day, matched weekly;
    - `piece`: by the piece or the job, as work put out is;
    - `term`: for a term, working every day of it but the days off;
    - `retained`: retained for a term, paid by the term and called only on summons, as a retainer or a stipend is.

  A `term` or `retained` period has `length`, an object whose `kind` is one of `days`, with `days`, at least 1; `marks`, from the mark `from` to the next day of the mark `to`, each a declared [mark](#marks) of a single day, the same mark for a year, as servants were hired from one Martinmas to the next; `years`, with `years`, at least 1, as an apprenticeship is; `office`, a term of an [office](#offices) ([M36](mechanisms.md#m36-office)) whose `pay` names the term of hire; and `life`, the worker's life. What follows is for a term, whether worked or retained, and is refused for a period by the day or the piece, except where it says otherwise.
- `pay`: optional. What is paid:
    - `terms`: the [obligation terms](#obligation-terms) on which it is stated and paid, which are not in days of labour, since days of labour are served, not paid. A wage in money and grain is a component of each.
    - `rates`: at least one, tried in order, the pay being at the first whose conditions hold. Each has `season`, optional, a declared mark whose days are its season; `settlement_kinds`, optional, the kinds of settlement in which it is paid, each given once; and `amount`, at least 1, in the unit of the terms' denomination: for each day worked by the day, for each batch of a recipe whose labour of the occupation the worker does by the piece, and for each day of a term. Only the last rate has no condition, so that every day has a rate, and none applies only where an earlier one also does, the kinds of settlement each lists being compared as sets. Pay with food and pay without are two terms of hire, one whose keep is at the table.
    - `paid`: optional, for a term. A [date expression](#date-expressions) for the days on which its pay is paid, written as a competition's days are. Absent, it is paid at the end of the term, so a term for life gives it. Pay by the day or the piece is paid at the end of the day or the week.
    - `short`: optional. The share the payer pays short, which becomes arrears, in thousandths, from 1 to 999. Absent, none, for any period.

  Absent, with no attached income, the worker works for keep alone.
- `attached`: optional, for a term, in place of `pay`. An income attached to the post ([M38](mechanisms.md#m38-tenure), [M37](mechanisms.md#m37-fund)), an object whose `kind` is `holding`, the yield of a holding tied to the post, with the `tenure` under which it is held, such as a benefice, a field held for service, an office share or a share of profits; or `fund`, the income of a fund tied to the post, with the `actor` and `fund` by their kinds.
- `keep`: optional. `resident`, for a term, when the worker lives in the employer's household as a resident dependant; or `table`, for any period, when the worker eats at the employer's table on the days worked, which lowers the need of the worker's own household for those days. Absent, neither.
- `advance`: optional. The `share` of the term's pay paid at the start, in thousandths, from 1 to 1000, and set against later pay, and `to` whom it is paid: `worker`, the worker's household; `parents`, the worker's parents' household; or `supplier`, whoever supplied the worker. It needs pay.
- `premium`: optional. The premium the worker's household pays the employer, as for an apprenticeship: `amount`, in base units of the money of account, at least 1; and `years`, optional, the years of a term in years that it buys off, at least 1 and fewer than the term's. A ladder of wants pays it at a `premium` rung ([Ladders of wants](#ladders-of-wants)).
- `held`: optional, false if absent. Whether the employer holds the pay until the worker leaves, as an obligation paid on leaving. It needs pay. Otherwise the pay goes to the worker's household, or to the master of a worker whose status does not receive its own wages ([M26](mechanisms.md#m26-bond)).
- `deductions`: optional, for any period with pay. Goods the employer supplies, whose value at their market price is deducted from the pay, each a declared `good` that is not a flow good, given once, with a `quantity` a day worked, at least 1.
- `days_off`: optional. A date expression for the days of the term on which the worker does not work, written as a competition's days are.
- `may_leave`: optional, true if absent. Whether the worker may leave before the end of the term.
- `status`: optional. A declared status the worker holds for the term ([M25](mechanisms.md#m25-status)), which is not bondable.
- `maximum`: optional, for any period with pay. A legal maximum for the pay: `when`, optional, a [condition](#conditions) on a switch under which it is in force, absent for always; `amount`, at least 1, in the unit and for the work of the pay's rates, and below some rate; and `share`, the share of hirings that keep to it, in thousandths, from 1 to 1000, the rest paying the rate. Wages are fixed by the ruleset, so the maximum changes what is paid, and through the rung at which a household withholds labour ([Ladders of wants](#ladders-of-wants)) how much day labour it offers. It creates no shortage of hands.

### Kinds of establishment

A kind of establishment, such as a bakery, a tavern or a smithy, is what every establishment of the kind shares: the weeks of working capital it keeps and its posts. Its recipes name it as their venue ([Recipes](#recipes)), and [building types](#kinds-of-work) list the kinds of establishment they house, so a kind does not name them. The city document names the kind of each establishment ([upper-layers.md](upper-layers.md#establishments)). A kind of establishment has:

- `id`;
- `working_capital`: the weeks of output whose inputs and wages it keeps back as working capital at each weekly pass, at least 1. A week's output is what would meet its share of a week's usual demand ([M13](mechanisms.md#m13-recipe)).
- `posts`: its posts, at least one, no occupation having two at one place of work. A post has:
    - `occupation`: the occupation of its workers.
    - `number`: the number of positions, an object whose `kind` is one of `fixed`, with `count`, at least 1; and `output`, as many as the labour of the occupation in the recipes worked at the establishment needs at its output, with `most`, optional, the most positions, at least 1, absent for no limit. A post by output needs a recipe worked at the kind with labour of its occupation.
    - `at`: optional. Where the work is done: `establishment`, at the establishment; `home`, in the worker's home, as work put out is; or `away`, away from the settlement. Absent, at the establishment.
    - `sources`: the sources from which the positions are filled, in order, at least one, each given once: `household`, the operator's own household, with its kin, resident dependants and bonded persons, of whom those a rural unit gives work only [in the unit](upper-layers.md#rural-units); `institution`, members of an institutional household the operator keeps ([M34](mechanisms.md#m34-institutional-household)); `owed`, labour owed to the operator ([M33](mechanisms.md#m33-labour-obligation)); and `hire` ([M31](mechanisms.md#m31-term-of-hire)).

Every occupation whose labour a recipe worked at the kind needs has a post at the kind, so that an establishment of the kind can staff its recipes.

### Labour budget

The labour budget is the rule that divides the hours of a household's able members, by labour group, among the claims on them ([M32](mechanisms.md#m32-labour-budget)). It runs for a household at each weekly pass, and again when a death, an illness, a move between households or an edit changes the household's position, and monthly for a rural unit. Its instances are the [labour groups](#labour-groups). The rung of a ladder of wants at which a household offers no more day labour is the ladder's `withhold` ([Ladders of wants](#ladders-of-wants)). The rest of the rule, all of it optional, is:

- `claims`: the order of the claims on a household's hours, each given once and all of them given: `trips`, regular trips, as to a well or a market; `recipes`, the household's recipes for its own consumption ([M13](mechanisms.md#m13-recipe)); `obligations`, labour obligations due in the period ([M33](mechanisms.md#m33-labour-obligation)); `holding`, the household's own holding or establishment, with crop tasks on their dates; `contract`, work contracted by the term or the piece; and `day-hire`, hire by the day. Absent, in that order. A claim is a place in the order, not a reference: `obligations` names no labour obligation.
- `compelled`: compelled service, the households that must take hire by the year when it is offered: `classes`, classes whose members are compelled, and `statuses`, statuses whose holders are, each optional, declared and given once, at least one of the two given; and `hire`, the [terms of hire](#terms-of-hire) they must take, at least one, each given once, each for a `term` worked whose occupation is open to every status compelled.
- `harvest`: harvest work, field work that a town's day labourers take in the harvest: `share`, the share of them who take it, in thousandths, from 1 to 1000; `distance`, the most distance to the fields in metres, at least 1; and `season`, the declared [mark](#marks) whose days are the harvest.
- `field_work`: hire for the tasks of crops, whose labour names no occupation: `hire`, the [term of hire](#terms-of-hire) on which hands are hired for them, for work by the day; and `distance`, the longest way from the land to the city, in metres, at least 1, at which hands of the city can be hired. Absent, nobody of the city is hired for them.
- `leaving_home`: the young who leave home to live as servants or apprentices in another household until they marry, each entry with `class`, the declared class of the household they leave; `sex`, optional, `female` or `male`, absent for either; `share`, the share of the young who leave, in thousandths, from 1 to 1000; `age`, the age in years at which they leave, at least 1; and `hire`, the term of hire they take, a `term` worked with `resident` keep. No two entries are for the young of one class and of a sex that both admit.
- `rural`: the order of the claims on a rural unit's hours each month, each given once and all of them given: `dues`, labour obligations owed; `crops`, crop tasks; `carriage`, carriage of its own goods up to the share of its labour that its route allows ([M22](mechanisms.md#m22-route-leg)); `craft`, craft and piece work; and `hire`, hire outside the unit. Absent, in that order.

### Labour obligations

A labour obligation is labour owed to an actor, an office or a household without a contract of hire, such as a town's days of labour, a freed person's days for a patron, labour services on a lord's land, a watch, the relay duty of villages on a road, or armed service ([M33](mechanisms.md#m33-labour-obligation)). Each row it creates is in days of a labour group, and its terms say whether the days may be commuted into money or a good, and at whose choice. A labour obligation has:

- `id`;
- `when`: optional. A [condition](#conditions) on a switch under which it creates rows. Absent, it always does.
- `source`: what it arises from, an object whose `kind` is one of:
    - `status`: a standing rule on the holders of the statuses that give the [key](#statuses) `key`, which a status gives;
    - `residence`: a standing rule on residence in the jurisdiction of an actor of the kind `actor_kind` ([M35](mechanisms.md#m35-corporate-actor));
    - `body`: a standing rule on membership of a body of the kind of actor `actor_kind`;
    - `holding`: a standing rule on a holding under the `tenure` ([M38](mechanisms.md#m38-tenure)), with which it passes;
    - `transition`: a status transition that names it in its `labour` ([Transitions](#transitions)), which some transition does;
    - `loan`: a loan of the kind `loan` ([M48](mechanisms.md#m48-loan)), repaid in days of the labour group in which the terms are stated;
    - `grant`: a grant by an actor of the kind `actor`.
- `base`: the units on which it is owed, an object whose `kind` is one of:
    - `person`: each person of the labour group whose days are owed;
    - `household`: each household;
    - `holding`: each holding, or with `by`, each `unit` of its `area` in square metres, of its `assessment` ([M39](mechanisms.md#m39-assessment)) in the assessment's unit, or of its `frontage` in metres, the unit at least 1;
    - `capital`: each head of a `good` counted in items, such as a yoke of oxen, a horse or a boat;
    - `member`: each member of the body whose membership is its `source`;
    - `community`: a community, which owes a total and allots it among its households by `allot`: `rotation`, each in turn; or by its `adult-men`, `assessment`, `frontage` or `band` of assessment.
- `creditor`: to whom it is owed, an object whose `kind` is `actor`, an actor of the kind `actor_kind`; `office`, the holder of the `office` ([M36](mechanisms.md#m36-office)); or `household`, the household the source gives, such as a lord, a former master or a lender.
- `use`: what the creditor uses the days for, an object whose `kind` is one of:
    - `establishment`: the creditor's establishments of the kind `establishment_kind`, whose posts are filled from owed labour;
    - `holding`: the creditor's holdings worked in hand, such as a demesne or designated fields;
    - `work`: a work of the kind `work` ([M55](mechanisms.md#m55-work)), with `upkeep`, optional, false if absent, true when the days go to its upkeep rather than to building it;
    - `office`: a post that is a duty, the `office`, such as a watch, a fire brigade or an unpaid office;
    - `leg`: carriage on legs of the kind `leg_kind` ([Kinds of leg](#kinds-of-leg)), as the relay duty of villages on a road;
    - `consignment`: carriage for the consignments that name it as their carrier ([Consignments](#consignments));
    - `armed-service`: armed service in a campaign ([M59](mechanisms.md#m59-campaign)).
- `amount`: how much is owed for each unit of the base, an object whose `kind` is one of `yearly`, `days` a year, in thousandths of a day, at least 1; `turn`, a turn of `days`, at least 1, every `every` days, at least the days of a turn; `task`, what the use's task needs, divided over the base; `need`, what the creditor calls as it needs, up to a `cap` of days a year in thousandths of a day, at least 1; and `extraordinary`, a call with a yearly `chance`, in thousandths from 1 to 1000, lasting `days`, in thousandths of a day, at least 1. A switched value.
- `with`: optional. The capital goods that serve with each person, such as a cart and its team, each with a `good` counted in items, given once in the list, and the `number` of heads of it, at least 1. Absent, persons serve alone.
- `keep`: optional. A duty of keep in place of hours: an animal of the creditor's placed with the household, which feeds it from its own stock and makes good its death. It has `good`, the animal, a good counted in items; `heads`, the heads placed with each unit of the base, at least 1; and `relief`, optional, the dues ([M42](mechanisms.md#m42-levy)) from which the household is relieved in return, each given once.
- `calls`: optional. When the days may be called, every condition given, at least one: `season`, a declared [mark](#marks) whose days are the season in which they may be called; `not_on`, declared marks on whose days they may not be, each given once; and `task_dates`, optional, false if absent, true when they are called on the dates of the use's own task, such as a crop task on a demesne, in place of a season. Only an amount of what a task needs, under every value of its switch, is called on the task's dates. Absent, the days may be called on any day.
- `exemptions`: optional. The exemptions and reduced rates, each with `by`, whom it applies to, and `rate`, optional, the share of the amount they still owe, in thousandths from 1 to 999, absent for none. `by` is an object whose `kind` is one of `status`, the holders of a declared `status`; `class`, the households of a declared `class`; `age`, persons whose `age` is within bounds; `sex`, persons of a `sex`; `household`, households whose members of the obligation's labour group number within the bounds `members`, such as a widow's household with no man in it; `office`, the holders of an `office`; and `owed-elsewhere`, those who owe the same service to another creditor. An exemption by status, age, sex or office applies to a person. Where a household owes the days rather than a person, and has members of the obligation's labour group, it owes the share that the least exempt of them would: all of it if one of them has no exemption, and nothing, in days or in what commutes them, if every one is wholly exempt. A household with no member of the group owes the days unless an exemption by `household` covers it. Bounds are written as a class's [bounds](#classes) are. No two exemptions apply to some of the same persons: two of a kind do not name the same status, class, sex or office, and the bounds of two by age, or of two by members, do not overlap. Bounds are compared by their values, without their notes.
- `terms`: the [obligation terms](#obligation-terms) of its rows, in days of a declared labour group. Commutation is written in them: a settlement in money or a good at a [day rate](#conversions) commutes the days at the payer's or the payee's choice, and parts in money or a good under a value of a switch commute them wholly while the switch has that value.
- `substitute`: optional, false if absent. Whether the debtor may hire a substitute to serve in its place.
- `proceeds_hire`: optional, false if absent. Whether the creditor spends what is paid in place of the days on hire for the same use. It needs terms under which something other than days of labour is paid, in a part or a medium of settlement.
- `during`: optional. What the creditor gives those who serve, an object whose `kind` is one of `ration`, a ration for each day served from the creditor's stock, eaten that day, with `goods`, at least one, each a `good` that is not a flow good, given once in the list, and a `quantity` a day, at least 1; `fare`, a fare `per_day` in base units of the money of account, at least 1 and below the reference day wage of the labour group whose days are owed, paid to the worker's household; and `official-rate`, for an obligation used for carriage on a leg or for consignments, the official tariff of the carriage `mode` ([Carriage](#carriage)), paid to the carrier's household. Absent, they serve at their own keep.
- `default`: optional. What follows when days are not served, an object whose `kind` is one of `arrears`, carried as arrears; `fine`, fined by the `levy` ([M42](mechanisms.md#m42-levy)), a [levy on the default](#levies-on-events) of a labour obligation, paid to the creditor; and `forfeit`, for an obligation that arises from a holding, the forfeiture of the holding ([M38](mechanisms.md#m38-tenure)). Absent, arrears.

An obligation of hours has `amount` and `terms`. A duty of keep has `keep` in their place, creates no rows of days, and has no `with`, `calls`, `substitute`, `proceeds_hire` or `during`, all of which are about the days served. It has no exemption by `household`, whose members are counted in a labour group, and no exemption with a `rate`, since it owes no amount of days to reduce. A post filled from owed labour, a consignment carried under an obligation and a household apart all need days, so none of them names a duty of keep.

A post filled from owed labour is filled from the labour obligations that owe days and are used at its kind of establishment, so a kind with such a post is the use of at least one.

### Kinds of institutional household

An institutional household is a household of non-kin kept by an actor that houses, feeds and sometimes pays its members, such as a garrison, a court, a religious house, a hospital, a school or a gang of public slaves, or a gathering of visitors who pay their own way ([M34](mechanisms.md#m34-institutional-household)). Its members are labour the keeper can direct, and it has no class. The city document gives each institutional household its kind, keeper and size ([upper-layers.md](upper-layers.md#households)). A kind of institutional household has:

- `id`;
- `keeper`: optional. The kind of actor ([M35](mechanisms.md#m35-corporate-actor)) that keeps it. Absent, it has no keeper, as a gathering of visitors has none.
- `building`: optional. The [building type](#kinds-of-work) that houses it. Absent, it has no building of its own.
- `places`: how many places it has, an object whose `kind` is `fixed`, a `count`; `per-thousand`, a `count` for each thousand residents of the settlement; or `per-establishment`, a `count` for each establishment of the declared kind `establishment_kind` that it serves. The count is at least 1. A switched value.
- `members`: optional. Who its members may be: `groups`, the declared labour groups of the members, absent for every group, and `statuses`, the declared statuses they hold, absent for any, each given once.
- `animals`: optional. The animals it keeps, which need food, each with a `good` counted in items, given once in the list, and the `heads` kept for each place, in thousandths, at least 1.
- `families`: optional, false if absent. Whether the members' families live with them as attached households, which remain ordinary households.
- `admission`: optional. The ways in which it admits members, an object whose `kind` is one of:
    - `hire`: hire by the keeper under a declared term of hire, `hire` ([M31](mechanisms.md#m31-term-of-hire)), which needs a keeper;
    - `transition`: a declared status `transition`, such as ordination or enlistment, that moves the person into a household of this kind ([Transitions](#transitions));
    - `bond`: a declared kind of `bond` ([M26](mechanisms.md#m26-bond)), the household being the master;
    - `need`: a test of need, up to the places: `sick`, optional, false if absent; `old`, optional, the age in years from which the old are admitted, at least 1; and `destitute`, optional, false if absent. At least one is given.
    - `cohort`: a `share` of the young of a declared `status`, in thousandths from 1 to 1000, taken at an `age` in years, at least 1, for the term of years that the stay gives, as into a young men's house, a temple school or a novitiate, which only a kind whose stay is a `term` takes;
    - `fee`: a `fee` paid by the entrant's household to the keeper, in base units of the money of account, at least 1, for board for life, which only a kind with a keeper whose members stay for life takes;
    - `recruitment`: with `when`, an optional [condition](#conditions) under which it recruits; `rate`, the share of those eligible recruited each year, in thousandths from 1 to 1000, a switched value, which gives a higher rate in dearth; `age`, optional, bounds on the age of those eligible, written as a class's [bounds](#classes) are; `statuses`, optional, the declared statuses of those eligible, each given once; `bounty`, optional, paid to a recruit by the keeper, at least 1, which needs a keeper; `sentence`, optional, false if absent, whether persons also enter by sentence; and `quota`, optional, where recruitment is compulsory, the recruits that each thousand households furnish a year, at least 1.

    No two ways are the same: of the same kind naming the same term of hire, transition, kind of bond or status, or two of `need`, `fee` or `recruitment`. Absent, it admits no one here.
- `stay`: how long a member stays, an object whose `kind` is `term`, `years`, at least 1; `life`; or `recovery`, until recovery or death, as in a hospital, with `recovery` and `death`, the shares who recover and who die each month, in thousandths, each at least 1 and the two together at most 1000.
- `exit`: optional. Where a member who leaves alive goes: `to`, an object whose `kind` is `home`, back to the household the member came from; `household`, a new household here; `away`, another settlement; or `bond`, bound service under a declared kind of `bond`; `bounty`, optional, paid to the leaver by the keeper, at least 1, which needs a keeper; and `grant`, optional, the [grant](#grants) of land made to the leaver ([M40](mechanisms.md#m40-transfer-of-a-holding)), as to a veteran on discharge, a grant without an occasion of its own, for a leaver who stays in the settlement. A kind whose members stay for life has none. Absent, back to the household the member came from.
- `residence`: optional, `full` if absent. Whether the members live and eat in, `full`, or live in part, eating at home, `part`.
- `support`: optional. How the keeper supports the members, which only a kind with a keeper gives: `rations`, optional, daily rations, each with a declared labour `group` of the members, an optional `occupation` they follow for a ration by rank, and `goods`, at least one, each a `good` that is not a flow good, given once in the list, and a `quantity` a day, at least 1, no two rations for the same group and occupation; `pay`, optional, the declared terms of hire ([M31](mechanisms.md#m31-term-of-hire)) on which members are paid, each given once and of an occupation they follow; `supply`, where the goods of the rations come from, each kind once, at least one where there are rations and none where there are not, an object whose `kind` is `market`, bought at market; `stores`, issued from the keeper's stores; `compulsory`, taken by the [compulsory purchase](#compulsory-purchases-and-sales) `purchase` ([M43](mechanisms.md#m43-compulsory-purchase-and-sale)), made by the keeper, of a good of the rations; or `land`, grown on land attached to it; and `endowment`, optional, the keeper's [fund](#funds) ([M37](mechanisms.md#m37-fund)) of an endowment that supports it. Absent, the members support themselves. The rations, but not their `supply`, are also those of the people of a rural unit whose master is the keeper, by [the rule of rural units](upper-layers.md#rural-units).
- `work`: optional. The work the members do: `occupations`, the declared occupations they follow, at least one, each given once; and `assign`, optional, false if absent, whether the keeper may assign them to any of its establishments, works and duties, which needs a keeper. Absent, they do no work for the keeper.
- `presence`: optional. When and where it is present, how it lodges and how it is funded, which a kind without a keeper or without a `building` gives. It has:
    - `schedule`: when it is here, an object whose `kind` is `permanent`, always; `marks`, on the days of declared `marks` ([M1](mechanisms.md#m1-calendar)), at least one, each given once, such as law terms, a session or a fair; `drawn`, at a frequency and length of stay drawn each year, with `visits`, the visits expected each year in thousandths, at least 1, and `days`, the days of a stay on average, at least 1 and at most the days of the calendar's longest year, 366 for the modern year; or `cycle`, one year in a cycle of `every` years, at least 2, such as alternate years, with `year`, optional, the year of the cycle in which it is here, counted from 0 at the start of the scenario and below `every`, 0 if absent, and `marks`, optional, the declared marks on whose days it is here in that year, each given once, as in an examination year, absent for the whole year.
    - `visits` and `passes`: optional. The settlements it visits and those it passes through, each given once, none in both. A household here always has neither.
    - `standing`: optional. The share of its places that stays here all year, in thousandths from 1 to 999. A household here always has none.
    - `lodging`: optional. How it lodges while here, in order of use, each kind once, an object whose `kind` is `keeper`, the keeper's own buildings, which needs a keeper; `rented`, rooms rented by the night at the `rent` ([M42](mechanisms.md#m42-levy)); or `hosts`, hosts who owe it lodging, given by exactly one of a declared `class`, a declared `status` and a kind of actor, `actor_kind`, such as religious houses that owe a right of hospitality, with `persons`, the persons each host lodges, and `days`, the days a year each host owes, each at least 1. Absent, it lodges in its own building, so a kind without a `building` gives it.
    - `funding`: optional. How it is funded while here, an object whose `kind` is `keeper`, the keeper's `fund` ([M37](mechanisms.md#m37-fund)) here; `remittance`, the [remittance](#remittances) `remittance` from the keeper's fund elsewhere, a standing remittance in money or goods, not a call, paid from the outside world to the keeper; or `outside`, money the visitors bring from the outside world, `per_day`, for each member and day here, in base units of the money of account, at least 1. A kind without a keeper is funded from outside. Absent, by the keeper's fund here.

    Absent, it is here always, in its own building, funded by its keeper here.

The lodging that hosts owe is a duty of its own, owed in kind to the institutional household, rather than a labour obligation ([M33](mechanisms.md#m33-labour-obligation)) or a levy ([M42](mechanisms.md#m42-levy)). The food and fodder taken for it while present are a compulsory purchase, named in its `support`.

### Checks

Loading checks the section in this order, and reports the first failure, naming the field:

- There is at least one labour group.
- Each labour group: its bounds give a bound and admit an age; its share is from 1 to 1000; its day wage is at least 1 and less than 2³¹; and no person of some sex and age falls in both it and an earlier group.
- Each occupation: its groups are declared, none twice; the first grade has no rise and every other grade has one; and each rise gives a condition, its years, fee and capital are at least 1, and it gives a fee or needs a vacancy only for an occupation that requires a body.
- Each term of hire: its occupation is declared; a term in days or years is at least 1, and its hiring marks are declared marks of a single day; it does not have both pay and an attached income. Its pay's terms check as [obligation terms](#obligation-terms) do and are not in days of labour; its rates are at least one, only the last without a condition, none applying only where an earlier one also does, each with a declared season, kinds of settlement given once and an amount of at least 1; its days of payment are only for a term and check as a competition's days do, and a term for life gives them; and its share paid short is from 1 to 999. An attached income, resident keep, an advance, a premium, held pay, days off, a term the worker may not leave and a status are only for a term. An advance, held pay, deductions and a maximum need pay. An advance's share is from 1 to 1000; a premium is at least 1, and the years it buys off are at least 1, of a term in years and fewer than its years; each deduction's good is declared, not a flow good and given once, with a quantity of at least 1; the days off check as a competition's days do; the status is declared and not bondable; and a maximum's condition checks, its amount is at least 1 and below some rate, and its share is from 1 to 1000.
- Each kind of establishment: its weeks of working capital are at least 1; it has a post; each post's occupation is declared and has no earlier post at the same place of work, its fixed number or most is at least 1, a post by output has an occupation whose labour a recipe worked at the kind needs, and it has a source, none twice, and is filled by hire only where its occupation has a term of hire and from owed labour only where a labour obligation that owes days is used at the kind; and each occupation whose labour a recipe worked at the kind needs has a post.
- The labour budget: the order of claims gives each claim once and every claim; compelled service names a class or a status, its classes and statuses are declared, none twice, and it names a term of hire, none twice, each declared, for a term worked and of an occupation open to every status it compels; harvest work has a share from 1 to 1000, a distance of at least 1 and a declared mark; each entry of leaving home has a declared class, a class and sex that no earlier entry admits, a share from 1 to 1000, an age of at least 1, and a declared term of hire for a term worked with the worker resident; and a rural unit's order gives each claim once and every claim.
- Each labour obligation: its condition checks; a key it reads is given by a status; one that arises from a transition is named in a transition's `labour`, where no other is in days of the same labour group and none is named beside one to keep an animal; a base by a measure of holdings gives a unit of at least 1, and a base of each holding gives none; a head of capital is a declared good, not a flow good, counted in items; a base of members arises from membership of a body; a use at an establishment names a declared kind. A duty of keep has none of the fields of hours, and its animal is a declared good, not a flow good, counted in items, with heads of at least 1 and dues of relief given once. An obligation of hours has an amount, which under every value has days, a cap and the days of a call of at least 1, a turn of at least 1 day that comes round no sooner than it ends, and a chance from 1 to 1000; each capital good that serves with the persons is a declared good, not a flow good, counted in items and given once, with a number of at least 1; its calls give a condition, a season that is a declared mark and not with the task's dates, marks it is not called on that are declared and given once, and the task's dates only for an amount of what a task needs under every value; it has terms, in days of labour, which check as obligation terms do and name only declared labour groups; it spends proceeds on hire only where its terms pay something other than days of labour; and a ration has a good, each declared, not a flow good and given once, with a quantity of at least 1, a fare is at least 1 and below the day wage of the terms' labour group, and an official rate is paid only for carriage on a leg or for consignments. Then each exemption names a declared status or class, gives bounds that give a bound and admit a value, applies to none of the persons an earlier exemption applies to, and has a rate from 1 to 999; and a duty of keep has no exemption by members and no rate; and only an obligation that arises from a holding forfeits it.
- Each kind of institutional household: its places, under every value, are at least 1 and name a declared kind of establishment; its members' labour groups and statuses are declared, each given once; each animal is a declared good, not a flow good, counted in items, given once, with heads of at least 1; no two ways of admission are the same, and each names a declared term of hire for a kind with a keeper, a declared transition that moves the person into a household of the kind, a declared kind of bond or a declared status, gives a need and an age of at least 1, a share from 1 to 1000 and an age of at least 1 for a kind whose stay is a term, a fee of at least 1 for a kind with a keeper whose members stay for life, or a recruitment whose condition checks, whose rate is from 1 to 1000 under every value, whose bounds give a bound and admit a value, whose statuses are declared and given once, and whose bounty and quota are at least 1, a bounty only with a keeper; its stay has years of at least 1, or shares who recover and die of at least 1 that together are at most 1000; an exit is only for a stay that ends, names a declared kind of bond and has a bounty of at least 1, only with a keeper; its work names declared occupations, at least one, each once, and assigns them only with a keeper; and its support is only with a keeper, each ration names a declared labour group of the members and an occupation they follow, no two for the same group and occupation, with goods as a labour obligation's ration has, each term of hire it pays on is declared, given once and of an occupation the members follow, and its supply gives each kind once, and is given exactly where there are rations. A kind without a keeper gives its presence, and so does a kind without a building, with its lodging. The presence's schedule names declared marks, at least one, each once, has visits of at least 1 and days from 1 to the days of the longest year, or a cycle of at least 2 years, a year below it and declared marks, each once; a household here always has no settlements it visits or passes through and no standing part; the settlements it visits and passes through are each given once, none in both; its standing part is from 1 to 999; its lodging gives each kind once, the keeper's buildings only with a keeper, and hosts by exactly one of a declared class, a declared status and a kind of actor, with persons and days of at least 1; and a kind without a keeper is funded from outside, with money of at least 1 a day.

The settlements visited and passed through and rents that kinds of institutional household name are references to sections not yet part of the format. The kinds of settlement of rates are resolved against [`settlements.json`](#settlements-and-works) by the final pass described under [References between sections](#references-between-sections). The kinds of work on which labour obligations are used, and the building types that house kinds of institutional household, are resolved against [`settlements.json`](#settlements-and-works) by the final pass described under [References between sections](#references-between-sections). The levies by which labour obligations fine days not served, each a levy on the default of a labour obligation, and the dues from which a duty of keep relieves the household, each a levy on a holding, each paid to the obligation's creditor, and the compulsory purchases that supply kinds of institutional household, each a purchase by the keeper of a good of the rations, and the remittances that fund kinds of institutional household while they are here, each a standing remittance in money or goods paid from the outside world to the keeper, are resolved against [`levies.json`](#levies-and-transfers) by the final pass described under [References between sections](#references-between-sections). The tenures that the section names, of attached incomes and of the holdings from which labour obligations arise, the assessment that labour obligations' bases read, and the grants made to those who leave kinds of institutional household, are resolved against [`holdings.json`](#holdings) by the final pass described under [References between sections](#references-between-sections). The kinds of actor that the section names, of the bodies that occupations require, of attached incomes, of the sources and creditors of labour obligations, with a body for one that arises from membership, and of the keepers of kinds of institutional household and the hosts who owe them lodging, are resolved against [`actors.json`](#corporate-actors) by the final pass described under [References between sections](#references-between-sections). So are the funds of attached incomes, the funds of the keepers of kinds of institutional household that endow and fund them, and the funds at which claims under the terms of a term of hire's pay are redeemed, each of which some kind of actor declares. A labour obligation's terms are in labour, so no claim under them is redeemed. So are the offices that labour obligations name, of their exemptions, creditors and uses, and the terms of hire for a term of office: an office pays its holder on each, and where an office held for life or at pleasure does, the term gives the days on which its pay is paid. The kinds of store that the terms of a term of hire's pay or of a labour obligation deliver to, the kinds of leg on which a labour obligation is used for carriage, and the modes of carriage whose official rate is paid to those who serve one, each of which, for an obligation used on a leg, travels on its kind of leg, are resolved against `markets.json` by the final pass described under [References between sections](#references-between-sections), as those of a bond's price are. The kinds of loan that labour obligations arise from are resolved against [`credit.json`](#credit-and-deficit) by the same pass: each is declared, borrowed by households, and lent by the obligation's creditor, a `household` for households or a dealer that lend, and an `actor` of the lender's kind for a fund or a stock. The labour obligations that the other sections name are resolved against this section by the same pass: the duties of restrictions in `goods.json`; the obligations that carry consignments in `markets.json`, each of which owes days and is used for the carriage of consignments; and the obligations by which a household apart owes its master days, each of which owes days and is owed to a household, and those that transitions create, each of which arises from a transition, in `society.json`. So are the kinds of institutional household that the other sections name: those whose members crew an actor's own fleet in `markets.json`, and those whose service prompts a transition, each of which, where the transition gives no years served, is a kind whose members do not stay for life, and those a transition moves a person into in `society.json`. The terms of hire that `society.json` names are resolved against this section by the same pass: a class's dependants and the dependants of its ladders' rungs; the terms whose premium a rung pays, each of which has a premium; and the terms whose end prompts a transition, each of which, where the transition gives no years served, is for a term that ends, other than for life. So are the labour groups of the persons a bond's price in day wages is for: every person of the sex and age that such a sum admits falls in a labour group, so that a price in day wages always has a day wage to multiply. The occupations, labour groups and kinds of establishment that the other sections name are resolved against this section by the final pass described under [References between sections](#references-between-sections): the kinds of establishment and occupations of working time in `time.json`; the occupations that buy claims in `money.json`; the kinds of establishment and labour of recipes, and the labour groups of crops' tasks, herds and conversions of land, in `production.json`; the kinds of establishment that own under stockholding rules and the occupations of carriage crews in `markets.json`; and the occupations of statuses, classes' grades and tests, bonds' prices and transitions' prompts, the grades that classes' grades name, and the kinds of establishment whose running prompts a transition, in `society.json`. A person's occupation, an establishment's kind and an institutional household's kind in the city document are resolved when a city is validated against the ruleset ([validation.md](validation.md#ruleset-keys)).

## Corporate actors

`actors.json` holds the section of corporate actors:

- `actors`: optional. The [kinds of actor](#kinds-of-actor) ([M35](mechanisms.md#m35-corporate-actor)).

Loading checks the section after the section of work: kinds of actor, whose members name the occupations of `work.json` and the statuses of `society.json`, whose bands of wealth are those of `society.json`, whose bodies joined by choice are named by the dues rungs of the ladders of wants of `society.json`, and whose rules name the statuses of `society.json`, the terms of hire of `work.json`, the goods of `goods.json`, the kinds of land of `production.json`, the marks of the calendar, the switches of `time.json` and the funds of the kind; and their offices, which name the classes, statuses and terms of hire, labour obligations and kinds of institutional household of those sections, the goods of `goods.json` and the kinds of store of `markets.json`; and their funds, which name the offices of the section, the kinds of establishment and of institutional household of `work.json`, the stockholding rules of `markets.json`, the goods of `goods.json` and the marks of the calendar. The fixed places of a body and the input each gives may depend on a switch; no other field of a kind of actor, an office or a fund does. A switch also dissolves the actors of a kind that need authorisation and lack it. The code is in `crates/tenure-core/src/ruleset/actors.rs`, `crates/tenure-core/src/ruleset/actors/office.rs` and `crates/tenure-core/src/ruleset/actors/fund.rs`.

```json
{
  "actors": [
    { "id": "crown" },
    { "id": "abbey" },
    {
      "id": "commune",
      "members": { "kind": "status", "status": "burgess" },
      "offices": [
        {
          "id": "echevin",
          "number": { "kind": "actor", "count": 12 },
          "eligible": { "office": "juror" },
          "filling": { "kind": "draw" },
          "term": { "kind": "years", "years": 1 },
          "assesses": true
        },
        {
          "id": "juror",
          "number": { "kind": "actor", "count": 100 },
          "eligible": { "classes": ["great", "notable"], "sex": "male" },
          "filling": { "kind": "rotation" },
          "term": { "kind": "years", "years": 1 }
        }
      ],
      "funds": [
        {
          "id": "chamber",
          "revenues": [{ "kind": "levy", "levy": "tallage", "share": 800 }, { "kind": "gifts" }],
          "charges": [
            {
              "id": "hospital",
              "amount": { "kind": "fixed", "money": 120000 },
              "purpose": { "kind": "institution", "institution": "hotel-dieu" }
            },
            {
              "id": "feast",
              "amount": { "kind": "share", "share": 50 },
              "purpose": { "kind": "mark", "mark": "michaelmas", "goods": ["wine"] }
            }
          ],
          "surplus": [{ "kind": "reserve", "target": { "kind": "money", "money": 480000 } }, { "kind": "pass", "fund": "granary" }],
          "deficit": "town-recourse"
        },
        {
          "id": "granary",
          "revenues": [{ "kind": "levy", "levy": "tallage", "share": 200 }],
          "charges": [{ "id": "stock", "amount": { "kind": "remainder" }, "purpose": { "kind": "stock", "rule": "town-granary" } }]
        }
      ]
    },
    {
      "id": "ward",
      "members": { "kind": "residents" },
      "rules": { "head": "alderman", "key": "frontage", "joint": { "default": "arrears" } },
      "offices": [
        {
          "id": "alderman",
          "number": { "kind": "actor", "count": 1 },
          "filling": { "kind": "appointment", "by": "overlord" },
          "term": { "kind": "life" },
          "collects": ["tallage"],
          "pay": { "share": 50 },
          "liable": true
        }
      ]
    },
    {
      "id": "village",
      "members": { "kind": "holders", "tenure": "villeinage" },
      "rules": {
        "groups": 10,
        "entry": { "consent": { "refused": 100 } },
        "head": "reeve",
        "key": "assessment",
        "joint": { "default": "forfeit" },
        "land": { "reallotment": { "years": 12, "land_kinds": ["arable"] }, "lets": { "tenure": "lease" } }
      },
      "offices": [
        {
          "id": "reeve",
          "number": { "kind": "actor", "count": 1 },
          "filling": { "kind": "rotation" },
          "term": { "kind": "years", "years": 1 }
        }
      ],
      "funds": [{ "id": "common-box", "revenues": [{ "kind": "holdings", "tenure": "lease" }] }]
    },
    {
      "id": "bakers-guild",
      "members": { "kind": "occupations", "occupations": ["baker"] },
      "rules": {
        "places": { "count": { "switch": "dearth", "values": { "declared": 20 }, "default": 24 } },
        "entry": { "apprentices": { "hire": "apprenticeship", "most": 2 }, "descent": true, "purchase": true },
        "ranks": ["yeomanry", "livery"],
        "head": "master",
        "work": { "no_night_work": true, "closed": ["sunday"] },
        "status": "burgess"
      },
      "authorisation": { "dissolved": { "switch": "sworn-associations", "values": ["suppressed"] } },
      "offices": [
        {
          "id": "master",
          "number": { "kind": "actor", "count": 1 },
          "filling": { "kind": "rotation" },
          "term": { "kind": "years", "years": 1 }
        }
      ],
      "funds": [{ "id": "box", "deficit": "guild-recourse" }]
    },
    { "id": "confraternity", "members": { "kind": "choice" } },
    { "id": "lord", "funds": [{ "id": "demesne", "deficit": "lord-recourse" }] }
  ]
}
```

### Kinds of actor

A kind of actor is what every corporate actor of the kind shares, such as a crown, a lord, a religious house, a commune or a guild ([M35](mechanisms.md#m35-corporate-actor)). The city document gives each actor its kind, its overlord, whether it is seated outside the map, and its jurisdiction ([upper-layers.md](upper-layers.md#actors)). An actor with members is a body, and its members are households. A kind of actor has:

- `id`;
- `members`: optional. The households that are members of each actor of the kind, which make it a body, an object whose `kind` is one of:
    - `occupations`: the households of those who practise the `occupations` in its jurisdiction, at least one, each given once, as a craft's are;
    - `status`: the households of the holders of the `status` in its jurisdiction;
    - `holders`: the households that hold under the [tenure](#tenures) `tenure` in its jurisdiction, as a village's are, a tenure open to households. A household that is not a member comes to hold under it: it is open to households, or to the members of a body that such a household can join, and a body whose members are holders is joined only by holding under its tenure, so a tenure open only to the members of bodies whose ways in lead back to it is refused;
    - `residents`: every household resident in its jurisdiction, as a ward's is;
    - `choice`: the households that join it by choice, at a `dues` rung of their [ladder of wants](#ladders-of-wants) that names the kind, as a fraternity's do. A household may belong to several.

  Absent, it has none, as a ruler, a state, a lord, a religious house or a trust has none.
- `rules`: optional. The [rules of the body](#rules-of-a-body), for a kind with members.
- `authorisation`: optional. Present, an actor of the kind needs its overlord's authorisation, such as a royal charter or letters patent, which the city document records as the actor's `authorised` ([upper-layers.md](upper-layers.md#actors)). An object with:
    - `dissolved`: optional. The `switch` and its `values` under which the actors of the kind without authorisation are dissolved, as a sworn association was when a ruler suppressed unchartered ones. Absent, they are never dissolved, and authorisation is a record only.
- `offices`: optional. The [offices](#offices) of each actor of the kind.
- `funds`: optional. The [funds](#funds) of each actor of the kind.
- `wealth_band`: optional. The [band of wealth](#bands-of-wealth), declared in `society.json`, that buildings built for its actors have. Absent, none.

A field of another section that names a body, such as the body an occupation requires or the members a restriction favours, names a kind with members. A `dues` rung of a ladder of wants names a body that households join by choice, and each such body is named by one, so that a household can join it.

### Rules of a body

The rules of a body are how many members it has, how they enter, its ranks and officers, the rules of work it sets them, the status its membership confers, how it shares among its members what it owes and answers for their failures, and what it does with land ([M35](mechanisms.md#m35-corporate-actor)). Its levies, such as an entry fee, dues and fines, are not rules of the body. What a practitioner of an occupation needs to rise in it, the years served, a fee to the body, capital and a vacant place, are the grades of the [occupation](#occupations), and whether practising it requires membership of a body is its `body`. Some rules fit only the bodies whose members are the practitioners of occupations, such as a craft, and some only bodies of holders, such as a village. The rules of a body are an object with:

- `places`: optional, for a body of the practitioners of occupations. A fixed number of places in each body, each a share that passes with its holder's establishment by sale or inheritance, as a closed company of bakers or of millers had. Absent, it is open. An object with:
    - `count`: the places in each body, at least 1. It may take a [switched value](#switched-values), as an authority raised or lowered the number.
    - `input`: optional. The quantity of an input that each place gives its holder in a year, such as a quota of grain to grind: the `good`, which is not a flow good, and the `quantity`, in thousandths of the good's unit or in items, at least 1, which may take a switched value.
- `tenants_excluded`: optional, false if absent. Whether its members' tenants are shut out of it.
- `groups`: optional. The size of the smaller groups within it, at least 2, whose members guarantee each other, such as a tithing of frankpledge. Absent, it has none.
- `entry`: optional. How a household enters it beyond the rule of its members, giving at least one of:
    - `apprentices`: optional, for a body of the practitioners of occupations. The apprentices a member may take: `hire`, the term of hire on which they are bound, which is for a term worked and of an occupation that the members practise, and `most`, optional, the most a member may have at once, at least 1. Absent, any number on any term. The length of the apprenticeship is the length of the term.
    - `descent`: optional, false if absent, for a body of the practitioners of occupations. Whether a member's child enters by descent.
    - `purchase`: optional, false if absent, for a body of the practitioners of occupations. Whether a household may enter by purchase of a place or a mastership.
    - `consent`: optional, for a body of holders. The consent it gives to the transfer of a holding to a newcomer, as a village community admitted outsiders: `refused`, the share of transfers it refuses, in thousandths, from 1 to 1000. Absent, a transfer needs none.
- `ranks`: optional. Its ranks, lowest first, each given once, such as the yeomanry and the livery. Absent, it has none.
- `head`: optional. The [office](#offices) of the kind that heads it, such as a master or a headman. Absent, it has no head.
- `wardens`: optional. The offices of the kind of its wardens, each given once.
- `register`: optional. The office of the kind that keeps its register of members.
- `work`: optional, for a body of the practitioners of occupations. The rules of work it sets its members ([M2](mechanisms.md#m2-working-time)), at least one of:
    - `no_night_work`: optional, false if absent. Whether night work is forbidden.
    - `closed`: optional. The [marks](#marks) of the days on which members' establishments are closed, each given once.
    - `search_reaches_others`: optional, false if absent. Whether its search for faults of work reaches non-members.
- `status`: optional. The [status](#statuses) that membership confers, such as citizenship of a town for a guild's members, which is not bondable. A body whose members are the holders of a status confers none.
- `key`: optional. The key by which it shares among its members what it owes as a whole and its own expenses ([M42](mechanisms.md#m42-levy)), one of `heads`, by the persons of each member's household; `households`, equally among them; `assessment`, by each member's assessment ([M39](mechanisms.md#m39-assessment)); `frontage`, by the frontage of each member's holdings; `band`, by each member's band of assessment; or `wealth`, by each member's wealth as the body judges it. Absent, it shares nothing among its members.
- `joint`: optional, for a body with a key. Joint liability: where a member fails to pay their share of what the body owes as a whole, the other members make it good by the key, as the households of a parish answered for its taille. An object with `default`, what the member who failed then owes: `arrears`, the same amount to the body, carried as arrears; or `forfeit`, for a body of holders, the holding, which falls in hand to the body. Absent, a member's failure leaves the body in arrears to its creditor.
- `land`: optional. What it does with land, giving at least one of:
    - `reallotment`: optional, for a body of holders. A general reallotment of its members' holdings by lot, every `years`, at least 1, of land of the [kinds](#kinds-of-land) `land_kinds`, at least one, each given once, none closed to all use, as some village communities reallotted their arable. Reallotment moves holdings and nothing else, so its members' tenure is a tenure of land.
    - `lets`: optional. The land it holds and does not need, such as waste that its members' common rights leave unused, which it lets on the [tenure](#tenures) `tenure`, held of any holder or of the body, and whose rent a [fund](#funds) of the kind receives as the dues and rents of its holdings under that tenure.

The head, wardens and register are each a different office. A body's head acts for it: where it is the superior of a holding in hand, as of a member's holding forfeit to it, its head regrants the holding by the regrant rule of the holding's [tenure](#tenures) ([M38](mechanisms.md#m38-tenure)). A body that takes forfeited holdings therefore has a head, and its members' tenure is held of any holder or of the body, so that a forfeited holding can fall in hand to it.

A place in a body with fixed `places` is empty while nobody holds it, as when the `count` rises. A place whose holder dies without an heir returns to the body and is empty, unless it is held under a [tenure](#tenures) with a superior, to whom it falls in hand. An empty place owes nothing, its `input` goes to nobody, and it has no share under the `key`, so the members it has bear the whole of what the body shares among them. It stays empty until a household enters the body and takes it.

Some of what a body does with land, liability and expenses is written elsewhere, once. Whether it is the superior of its members' holdings is their tenure's superior. The common rights its members hold, with their stints, are the [common rights](#common-rights) that name its kind as their holders. The levies, dues, loans and duties it answers for as a whole each name it as the community that owes them, and each says whether and how it may be commuted: a watch is a [labour obligation](#labour-obligations) whose source is membership of the body, owed by it as a community, which allots its days by the obligation's own allotment; goods supplied at an actor's price are a rule of compulsory purchase ([M43](mechanisms.md#m43-compulsory-purchase-and-sale)); and a levy in its product is a levy ([M42](mechanisms.md#m42-levy)). Its spending on a hall, feasts, a priest and an almshouse are charges of its [funds](#funds), and what its members pay toward its expenses is a levy that it apportions among them by its key.

### Offices

An office is a post of an actor that carries one of its functions, such as heading it, collecting its levies, assessing, judging, keeping its stores or commanding an institutional household it keeps ([M36](mechanisms.md#m36-office)). Its holder is a person. An office is declared on its kind of actor, and its identifier is unique across the ruleset, not only within the kind, so that the other sections name an office by its identifier alone. Entry and confirmation fees and a yearly charge on an office are levies ([M42](mechanisms.md#m42-levy)), not fields of the office. An office has:

- `id`;
- `number`: how many hold it, an object whose `kind` is one of `actor`, with `count`, at least 1, for each actor of the kind; `district`, with `count`, at least 1, for each district of the actor's jurisdiction, such as the alderman of each ward; or `households`, with `households`, at least 1, one for each so many households of the jurisdiction;
- `eligible`: optional. Who may hold it, besides the statuses to which it is open, with at least one of `classes`, the [classes](#classes) of the households whose members may hold it, each given once; `sex`, `female` or `male`; `age`, bounds in years, with `at_least` or `below` or both, as a [labour group](#labour-groups)'s are; `body`, a kind of actor with members, of a body of which the holder's household is a member; and `office`, a lower office the holder has held, as a step on a ladder of offices. Absent, anyone of a status to which it is open;
- `filling`: how it is filled, an object whose `kind` is one of:
    - `appointment`: by the actor's head or its overlord, as `by`, `head` or `overlord`, where the head of a body is the office its [rules](#rules-of-a-body) name as `head`, other than this one, with `outside`, optional, true for a holder from outside the settlement whose household arrives with the appointment and leaves at the end of the term ([M62](mechanisms.md#m62-movement-of-persons-and-households)), false if absent;
    - `draw`: a draw for a term among the eligible, weighted by precedence and wealth. No voting is modelled;
    - `rotation`: rotation among the members of the actor, which is a body;
    - `draft`: draft in rotation, a duty post of the [labour obligation](#labour-obligations) `obligation`, which owes days used at the office;
    - `inheritance`: inheritance, with `confirmed`, optional, true where the overlord confirms the heir, false if absent;
    - `holding`: a holding under the [tenure](#tenures) `tenure`, a tenure of offices, which may be sold, divided or let as the tenure's rights allow;
- `term`: how long a holder holds it, an object whose `kind` is one of `months`, with `months`, at least 1, as in a rotation; `years`, with `years`, at least 1; `life`; or `pleasure`, at the pleasure of whoever appoints to it, for an office filled by `appointment`;
- `pay`: optional. What its holder is paid, with at least one of `hire`, a [term of hire](#terms-of-hire) for a term of office, for a salary or an attached income, or by the piece, for fees for each act; and `share`, the share of what the office collects that the holder keeps, in thousandths from 1 to 1000, for an office that collects. Absent, nothing;
- `spending`: optional. The least the holder spends of their own money in the term on the office's purpose, such as games, a service or a feast, bought by their household: `amount`, in base units of the money of account, at least 1; `goods`, the goods it buys, at least one, each given once, none a flow good; and `allowance`, optional, the allowance toward it from a fund of the actor, with `amount`, in base units of the money of account, at least 1, and `fund`, a [fund](#funds) of the office's kind of actor. Absent, none;
- `liable`: optional. True where the holder makes good from their own property a shortfall in what the office collects or keeps; false if absent;
- `collects`: optional. The levies ([M42](mechanisms.md#m42-levy)) it collects, each given once, its court's fines among them;
- `assesses`: optional. True where it makes the surveys of the [assessment](#assessment) ([M39](mechanisms.md#m39-assessment)) in its actor's jurisdiction, which are then made during a run; false if absent;
- `keeps`: optional. What it keeps, each given once, an object whose `kind` is `household`, the [institutional households](#kinds-of-institutional-household) of the kind `institution` that its kind of actor keeps, which it commands; or `store`, the actor's stores of the [kind](#kinds-of-store) `store_kind`, which lies somewhere other than households' dwellings and rural units;
- `status`: optional. The [status](#statuses) that holding it confers for as long as it is held, which is not bondable and is not barred from the office by its `offices`.

An office, other than one filled by `holding`, ends before its term on the day its holder takes a [status](#statuses) barred from it by the status's `offices`. That end prompts `office-ended` [transitions](#transitions), but not `served` ones, since the term is not completed. No other condition on who may hold the office ends it: those of `eligible` are tested only when a place is filled.

#### Unfilled places

A place in an office goes to nobody who is not eligible, so when too few people are eligible, as in a small town with a long list of offices, some places stay empty. A place left empty for want of anyone eligible is tried again at each later occasion until it is filled. The occasions are the days on which a term of the office begins, for a term in months or years; the first day of each year, for an office held for life or at pleasure; and, for an office filled by `holding`, the regrant of the holding.

A place that empties before its term ends, as at its holder's death, is filled the same day by the office's `filling`, and in an office with a term in months or years the new holder serves the rest of the term. For part of a term, the `spending`, its `allowance` and any pay fixed by the year are in proportion to the days served, and the part does not count as a term served for a `served` transition. An office filled by `holding` goes instead with the holding, by its succession or regrant. Where nobody eligible is found, or the actor has no overlord to make an appointment that is the overlord's, the place stays empty until the next occasion.

While a place is empty, what its holder would pay or do is not owed, and nothing is owed to its holder:

- The holder's `spending` is not made, and the fund gives no `allowance` toward it. No shortfall is made good for want of a `liable` holder. No [levy](#levies-and-transfers) on entering the office or on its holder arises.
- The place has no pay. A fund's charge for the office's pay is met only for the places that are filled, and a charge of a `fixed` sum or a `share` is not met while all of them are empty.
- The place confers no status or grade, exempts nobody, and ends no term, so it prompts no transition.

Where some places in the office are filled, their holders do all of its work and receive all that is shared among its holders. Where none is:

- The levies it `collects` are still owed. Another office that collects them does so, and if there is none they are paid straight to the payee.
- Receipts of a levy assigned to the office's holder go to the actor instead, and an office's share of a [gift](#gifts-and-offerings) is divided among the other offices named with it, by their shares. If none of those has a holder either, the actor keeps the gift.
- The surveys it `assesses` are not made, and the last assessment stands, unless another office makes them.
- What it `keeps` stays the actor's, run by the rules of the household or store, with nobody in command.
- [Labour](#labour-obligations) owed to its holder is not owed.
- The payer answers for the arrears of a [remittance](#remittances) that the office would answer for.
- A body with no head appoints nobody, so an office filled by its head's appointment stays empty until it has one. The regrant rules and the other [rules of the body](#rules-of-a-body) apply without the head.
- A lower office that nobody has held admits nobody to the offices above it.

The statuses open or closed to an office, the grades a class gives by office, the transitions an office's end prompts, and the labour obligations owed to an office, used at one or from which its holders are exempt name offices in the other sections.

### Funds

A fund is an account of an actor with its own balance of money and stocks of goods, the revenues assigned to it, the charges it meets in order, and its rules for a surplus and a deficit, such as a state's treasury, a revenue tied to one expense or an endowed trust ([M37](mechanisms.md#m37-fund)). A fund is declared on its kind of actor, and its identifier is unique within the kind, so that the other sections name a fund by its kind of actor and its identifier, or by its identifier alone where the kind of actor is implied: the consignment's for the proceeds and depot purchases of a consignment, the keeper's for the endowment and funding of a kind of institutional household, and the office's for an office's allowance. The fund at which a claim is redeemed is one that some kind of actor declares, since the issuer of a claim is not yet given. A restricted fund that a gift or a bequest creates during a run is not declared. A fund has:

- `id`;
- `revenues`: optional. The revenues assigned to it, none given twice, each an object whose `kind` is one of `levy`, a `levy` ([M42](mechanisms.md#m42-levy)), with `share`, optional, the share of it in thousandths from 1 to 1000, all of it if absent; `holdings`, the dues and rents of the holdings held of the actor under the [tenure](#tenures) `tenure`, which is held of any holder or of the kind; `establishments`, the takings of the actor's establishments of the [kind](#kinds-of-establishment) `establishment_kind`; `remittance`, a [remittance](#remittances) `remittance` received, paid to the kind and not in days of labour; `dues`, the dues that households pay the actor, a body they join by choice, at the `dues` rungs of their [ladders of wants](#ladders-of-wants) that name it; `gifts`, the [gifts](#gifts-and-offerings) paid into the fund by the actor; or `loans`, the charges on the actor's loans of the kind `loan` ([M48](mechanisms.md#m48-loan)). The funds of a kind of actor share a levy in shares that come to at most the whole of it, and no two of them are assigned any other revenue;
- `charges`: optional. The charges it meets, in order, each with an `id`, unique within the fund; `amount`, an object whose `kind` is one of `fixed`, a sum of `money` a year, at least 1 base unit; `head`, a sum of `money` a year for each holder of the office or member of the institutional household it pays for; `share`, a `share` of the fund's revenue in thousandths from 1 to 1000, the shares of a fund's charges coming to at most 1000; or `remainder`, what remains after the charges before it, for the last charge only; and `purpose`, an object whose `kind` is one of:
    - `office`: the pay of an [office](#offices) `office` of the actor;
    - `institution`: the support of the actor's [institutional households](#kinds-of-institutional-household) of the kind `institution`, which the kind of actor keeps;
    - `allowance`: an allowance to the actor's family household, for a kind of actor that is not a body;
    - `upkeep`: the upkeep of the actor's works of the [kind of work](#kinds-of-work) `work`;
    - `remittance`: the [remittance](#remittances) `remittance` sent, paid by the kind and not in days of labour, which no other charge of the kind's funds pays. The charge gives the remittance its place among the fund's charges;
    - `debt`: the service of the actor's debt on loans of the kind `loan` ([M48](mechanisms.md#m48-loan));
    - `distribution`: the [distribution](#distributions) `distribution`, which the kind gives, of money or with a budget rather than from stock;
    - `stock`: purchases for the stock the [stockholding rule](#stockholding-rules) `rule` gives, whose owner is the fund;
    - `mark`: spending on a [mark](#marks) `mark`, the purchase of the `goods` used that day, such as those of games or a festival, at least one, each given once, none a flow good;
    - `building`: building works of the [kind of work](#kinds-of-work) `work`;
    - `gifts`: [gifts](#gifts-and-offerings) of the declared kinds to households or the outside world.

  An `office`, `institution`, `upkeep`, `remittance`, `debt`, `distribution` or `stock` charge pays for something with a cost of its own, and its amount is the most the fund pays towards it in a year. An office with no `hire` has no such cost, and the amount is its pay. The fund pays no more than the cost, and the rest of the amount stays in the fund for its later charges and its surplus rule. Only money paid counts towards the amount, not goods from the fund's stock or labour that it does not pay for.

  What none of these covers goes unmet, and is not a reason to follow the deficit rule. Unmet upkeep lowers the [condition](#costs-and-keepers) of the works, a distribution goes only as far as the amount does, unpaid pay and the unpaid part of a [remittance](#remittances) are carried as arrears, and unpaid debt stays owed, with the steps of the loan's [rule of default](#rules-of-default) open to the lender if the [kind of loan](#kinds-of-loan) has one.
- `restriction`: optional. How its purposes and holdings are restricted, an object whose `kind` is `fixed`, its purposes are fixed and its holdings cannot be sold; or `term`, it and its revenue last for `years`, at least 1, for one work of the [kind of work](#kinds-of-work) `work`. A restricted fund does not pass its surplus to another. Absent, they are not restricted;
- `surplus`: optional. The surplus rule, what the fund does with what remains after its charges, as steps in order, each of a different kind, for a fund with no `remainder` charge. Each step is an object whose `kind` is one of `reserve`, hold a reserve up to a `target`, an object whose `kind` is `money`, a sum of `money`, at least 1 base unit, `resident`, a sum of `money`, at least 1 base unit, for each person who lives in the settlement, or `stock`, a `quantity`, at least 1, of a `good` that is not a flow good; `debt`, pay down debt; `build`, build works of the [kind of work](#kinds-of-work) `work`; `buy`, buy holdings or rent charges ([M40](mechanisms.md#m40-transfer-of-a-holding), [M48](mechanisms.md#m48-loan)); `lend`, lend ([M48](mechanisms.md#m48-loan)); `widen`, widen the fund's `charges`, at least one, each given once; or `pass`, pass the rest to another `fund` of the actor, as the last step, where the funds the surplus passes through do not lead back to this one. Absent, the surplus stays in the fund;
- `deficit`: optional. The [deficit rule](#deficit-rules) ([M50](mechanisms.md#m50-recourse)) the fund follows when it cannot meet its charges, one for the fund's kind of actor. Absent, the charges it cannot meet go unmet.

The transfers between funds and from them, such as a loan between funds of one actor, an allowance paid to the family household, and a gift, are made during a run, not declared.

### Checks

Loading checks the section in this order, and reports the first failure, naming the field:

- Each kind of actor: a body of those who practise occupations names at least one, each a declared occupation given once; a body of the holders of a status names a declared status; and a body that households join by choice is named by a `dues` rung of the ladder of wants of a class or of a grade of one. Its band of wealth, if it names one, is declared. Its rules, in the order of their fields, are those of a kind with members: its fixed places are at least 1 under every value of their switch, of a body of the practitioners of occupations, and their input is a declared good that is not a flow good, in a quantity of at least 1; its groups are of at least 2; its entry gives at least one rule, its apprentices and entry by descent or purchase are of a body of the practitioners of occupations, its apprentices are bound on a declared term of hire for a term worked of an occupation the members practise, and the most a member may have at once is at least 1, and its consent is of a body of holders and refuses a share from 1 to 1000; its ranks are given once; its head, wardens and register are offices of the kind, each a different office; its rules of work are of a body of the practitioners of occupations and set at least one rule, closing on declared marks given once; the status it confers is declared, not bondable, and not of a body of the holders of a status; its joint liability is of a body with a key, and a forfeit of the holding is of a body of holders with a head; and its land gives at least one rule, its reallotment is of a body of holders, every 1 year or more, of declared kinds of land given once, none closed to all use, and the tenure on which it lets land is one whose holdings' dues and rents a fund of the kind receives. Its authorisation dissolves actors under a declared switch and declared values of it.
- No two kinds of actor declare an office with one identifier.
- Each office, in the order of its fields: its number and term are at least 1; who may hold it gives at least one condition, its classes are declared and given once, its bounds on age admit some age, and none is below 0, its body is a kind of actor with members, and its lower office is declared and does not need the office itself to have been held, by way of the offices below it; an office appointed by its head is not of a body without a head in its rules, nor the office that heads it; an office filled by rotation is of a body, and one filled by draft names a declared labour obligation that owes days used at the office; an office held at pleasure is filled by appointment; its pay gives at least one part, its term of hire is declared and is for a term of office or by the piece, and its share is from 1 to 1000 and is of an office that collects; its spending is at least 1, on at least one declared good given once, none a flow good, with an allowance of at least 1; its levies are given once; a liable office collects or keeps something; what it keeps is given once, a kind of institutional household that its kind of actor keeps or a declared kind of store that lies somewhere other than households' dwellings and rural units; and the status it confers is declared, not bondable, and not barred from the office, by a closed list that names it or an open list that leaves it out.
- Each fund of each kind of actor, in the order of its fields: the share of a levy assigned to it is from 1 to 1000, its kinds of establishment are declared, and only a body that households join by choice is assigned `dues`; each charge's sum is at least 1 base unit and its share from 1 to 1000, a charge of what remains is the last, a sum a head pays for an office or an institutional household, and the shares of the fund's charges come to at most 1000; a charge pays for an office of the kind, a kind of institutional household the kind keeps, an allowance of a kind that is not a body, purchases for a declared stockholding rule whose owner is the fund, or spending on a declared mark on at least one declared good given once, none a flow good; a term of restriction is at least 1 year, and a restricted fund does not pass its surplus on; and a fund with a surplus rule has no charge of what remains, and its steps are each of a different kind, a reserve of money is at least 1 base unit and one of stock at least 1 of a declared good that is not a flow good, a widening names at least one of the fund's charges, each once, and a passing is the last step and names another fund of the kind, by funds that do not lead back to this one.
- The funds of each kind of actor: they share a levy in shares that come to at most the whole of it, and no two of them are assigned any other revenue.

The kinds of work that funds name are resolved against [`settlements.json`](#settlements-and-works) by the final pass described under [References between sections](#references-between-sections). The deficit rules and kinds of loan that funds name are resolved against [`credit.json`](#credit-and-deficit) by the final pass described under [References between sections](#references-between-sections): the deficit rule a fund follows is declared, for its kind of actor and has no `transfer` step from the fund itself; the charges a fund receives on loans are on a kind that its kind of actor lends, from a fund or its stock; the debt a charge services is on a kind that its kind of actor borrows; and a fund whose surplus rule has a `lend` step is the fund of some kind of loan lent from a fund. The levies that offices collect and that funds are assigned, the remittances that funds receive and whose charges pay them, the distributions that funds' charges pay for, and the gifts that funds receive and give, are resolved against [`levies.json`](#levies-and-transfers) by the final pass described under [References between sections](#references-between-sections): a levy assigned to a fund is paid to the fund's kind of actor, a remittance is paid to or by it as above, a distribution is given by it and does not give goods from stock, some gift is paid into each fund with a `gifts` revenue, and some gift to households or the outside world is declared for each `gifts` charge. The tenures of bodies of holders, of the land that bodies let, of offices held as holdings and of funds' holdings, and the assessment that bodies' keys and offices that assess read, are resolved against [`holdings.json`](#holdings) by the final pass described under [References between sections](#references-between-sections). The kinds of actor that the other sections name are resolved against this section by the final pass described under [References between sections](#references-between-sections): the kinds of actor that act on triggers in `time.json`; those of mints and of the rate tables an actor posts in `money.json`; those in whose jurisdiction restrictions apply, whose members they favour and whose funds receive their fees in `goods.json`; those whose members hold common rights and whose funds receive their dues in `production.json`; those of forms' sale-only rules, of bounds on prices, of funds that own under stockholding rules, of the jurisdictions in which modes of carriage are forbidden, and of consignments, in `markets.json`; those of the bodies of statuses, of transitions' prompts and payments, and of the bodies whose dues rungs of ladders of wants pay, in `society.json`; and those of the bodies that occupations require, whose members are the practitioners of the occupation, of attached incomes, of the sources and creditors of labour obligations, and of the keepers of kinds of institutional household and the hosts who owe them lodging, in `work.json`. The pass refuses a kind without members where a body is named, and dues paid at a rung to a body that households do not join by choice. So are the offices that the other sections name: those open or closed to statuses, those of classes' grades, and those whose end or term served prompts a transition, in `society.json`, where an `office-ended` transition names an office not held for life, and a transition at the end of a term served that gives no years names an office held for a term that ends; and those of the exemptions, creditors and uses of labour obligations in `work.json`. Each term of hire for a term of office in `work.json` is the pay of an office, and where an office held for life or at pleasure pays on it, it gives the days on which its pay is paid. So are the funds that the other sections name: those that receive restrictions' fees in `goods.json` and common rights' dues in `production.json`; those that own under stockholding rules, and those whose goods consignments move, to which they pay their proceeds and from which their depots buy, in `markets.json`; those that receive transitions' payments in `society.json`; and those of attached incomes, and the keeper's funds of the endowments and funding of kinds of institutional household, in `work.json`. The funds at which claims under the terms of bonds' prices, transitions' payments and terms of hire's pay are redeemed are each a fund that some kind of actor declares. An actor's kind in the city document is resolved when a city is validated against the ruleset ([validation.md](validation.md#ruleset-keys)).

## Holdings

`holdings.json` holds the section of holdings:

- `tenures`: optional. The [tenures](#tenures) ([M38](mechanisms.md#m38-tenure)).
- `owner_kinds`: optional. The [kinds of owner](#kinds-of-owner) of open holdings.
- `assessment`: optional. The [assessment](#assessment) of holdings or households ([M39](mechanisms.md#m39-assessment)).
- `price`: optional. The [price rule](#the-price-rule) that gives a holding's value ([M40](mechanisms.md#m40-transfer-of-a-holding)).
- `first_refusal`: optional. Those who have [first refusal](#sale) of a holding for sale ([M40](mechanisms.md#m40-transfer-of-a-holding)).
- `empty_property`: optional. The owners who offer [empty property](#sale) for sale ([M40](mechanisms.md#m40-transfer-of-a-holding)).
- `grants`: optional. The [grants](#grants) of holdings ([M40](mechanisms.md#m40-transfer-of-a-holding)).
- `succession`: the [rules of succession](#succession) of estates ([M41](mechanisms.md#m41-succession)).

Loading checks the section after the section of corporate actors: tenures, whose holders name the statuses of `society.json` and the kinds of actor of `actors.json`, whose superiors name kinds of actor, whose terms name the marks of the calendar, the offices of `actors.json` and the labour obligations of `work.json`, whose offices are checked against the offices of `actors.json` filled by holding, whose portions name the goods of `goods.json` and the funds of `actors.json`, whose capital names goods and comes from the funds of `actors.json`, whose forfeiture names switches, whose regrant rules name the labour obligations and terms of hire of `work.json` and other tenures, whose conditions of sale are checked against the rules of the bodies of `actors.json`, and whose rules of succession are checked against the labour obligations of `work.json`; the assessment, which names the goods of `goods.json`, the kinds and grades of land of `production.json`, the switches and the kinds of actor of `actors.json`, and is made by the offices of `actors.json` that assess; and grants, which name the kinds of actor and offices of `actors.json`, the kinds of land of `production.json`, the statuses of `society.json` and tenures, and are named by the transitions of `society.json` and the kinds of institutional household of `work.json`; and the rules of succession, which name the statuses, classes and transitions of `society.json`, the kinds of actor of `actors.json` and the bands of the assessment, and are checked against the bonds and ladders of wants of `society.json` and the tenures. A tenure's rights, its regrant rule and the licence an actor needs to buy under it may depend on a switch, as a ruler forbade the sale of land, and its forfeiture by the superior's act is under one; no other field of a tenure, a kind of owner, the assessment, the price rule, first refusal, a grant or a rule of succession depends on a switch, though a switch may prompt a survey. The code is in `crates/tenure-core/src/ruleset/holdings.rs`.

```json
{
  "tenures": [
    {
      "id": "freehold",
      "objects": ["parcel", "dwelling", "rural-unit", "land"],
      "superior": { "kind": "none" },
      "term": { "kind": "heritable" },
      "rights": { "sell": true, "divide": { "floor": { "kind": "frontage", "at_least": 4 } }, "sublet": true, "pledge": true, "bequeath": true, "seizable": true }
    },
    {
      "id": "villeinage",
      "statuses": { "open": ["serf"] },
      "holders": [{ "kind": "household" }],
      "objects": ["land", "dwelling"],
      "superior": { "kind": "actor", "actor_kind": "lord" },
      "term": { "kind": "heritable" },
      "rights": { "sell": { "switch": "enfranchisement", "values": { "granted": true }, "default": false }, "surrender": true },
      "sale": { "consent": { "refused": 200 } },
      "forfeiture": { "arrears": 3, "absence": { "years": 1, "substitute": true } },
      "regrant": {
        "switch": "vacancy-decree",
        "values": { "in-force": { "kind": "taker", "years": 2 } },
        "default": { "kind": "let", "lowered": { "step": 100, "floor": 500 } }
      },
      "succession": { "passes": { "kind": "whole", "heir": "eldest-son" }, "age": 15, "minority": { "kind": "wardship" }, "approval": { "refused": 100 } }
    },
    {
      "id": "lease",
      "objects": ["parcel", "dwelling", "land"],
      "superior": { "kind": "any" },
      "term": { "kind": "years", "years": 9, "start": "michaelmas" },
      "rights": { "sublet": true, "bequeath": true },
      "upkeep": "superior"
    },
    {
      "id": "lease-with-stock",
      "holders": [{ "kind": "household" }],
      "objects": ["land"],
      "superior": { "kind": "any" },
      "term": { "kind": "years", "years": 6 },
      "capital": { "goods": [{ "good": "wheat", "quantity": 400000 }, { "good": "sheep", "quantity": 40, "allowed": 50 }] }
    },
    {
      "id": "prebend",
      "holders": [{ "kind": "member", "actor_kind": "church" }],
      "objects": ["office"],
      "superior": { "kind": "actor", "actor_kind": "church" },
      "term": { "kind": "lives", "lives": 1 },
      "portion": { "fund": "chapter-chest", "goods": [{ "good": "wheat", "quantity": 2000 }] },
      "regrant": { "kind": "bid" }
    }
  ],
  "owner_kinds": [{ "id": "owner-occupied" }, { "id": "private-landlord", "lets": true }],
  "assessment": {
    "denomination": { "kind": "good", "good": "wheat" },
    "survey": { "kind": "yield", "rates": [{ "land": "arable", "grade": "good", "rate": 1200000 }, { "land": "arable", "rate": 800000 }] },
    "surveys": { "kind": "command" },
    "cost": 2,
    "official": ["lord"],
    "bands": [{ "bands": [{ "id": "landless", "at_least": 0 }, { "id": "holder", "at_least": 1 }] }]
  },
  "price": { "kind": "purchase", "years": 20 },
  "first_refusal": ["kin", "neighbours"],
  "grants": [
    { "id": "veterans-lots", "actor": "lord", "land": "arable", "area": 50000, "tenure": "villeinage" },
    { "id": "founders-lots", "actor": "lord", "land": "arable", "area": 80000, "tenure": "freehold", "occasion": { "kind": "foundation" } }
  ],
  "succession": [
    {
      "statuses": ["serf"],
      "children": { "kind": "eldest-son" },
      "provisions": [{ "heir": { "kind": "spouse" }, "takes": { "kind": "support" } }],
      "no_heir": { "kind": "actor", "actor_kind": "lord" },
      "claim": { "actor_kind": "lord" }
    },
    {
      "children": { "kind": "all", "eldest": 1000 },
      "provisions": [{ "heir": { "kind": "spouse" }, "takes": { "kind": "life", "share": 333 } }],
      "free": 200,
      "undivided": { "kind": "years", "years": 3 },
      "portion": { "to": "daughters", "share": 100, "counted": true, "kept": true },
      "debts": "estate",
      "no_heir": { "kind": "actor", "actor_kind": "lord" }
    }
  ]
}
```

### Tenures

A tenure is the terms on which a holder has an object: from whom, for how long and with what rights ([M38](mechanisms.md#m38-tenure)). The city document gives each holding its object, its tenure, its holder and the holding it is held of, if any, so that holdings held of holdings make chains of owner, head tenant and occupier ([upper-layers.md](upper-layers.md#holdings)). A tenure has:

- `id`;
- `statuses`: optional. The statuses ([M25](mechanisms.md#m25-status)) whose holders' households may hold under it, as `{"open": [...]}`, or those whose holders' households may not, as `{"closed": [...]}`, each list naming at least one, each once, as a status's occupations are written. A household's status in a dimension is its head's. An open status holds property. Absent, a household whose head holds a status that holds property may hold under it. The tenures open to a status are stated here and nowhere else.
- `holders`: optional. The kinds of holder that may hold under it, each an object whose `kind` is one of:
    - `household`: a household, which is an authored household or an ordinary one assigned to an open holding;
    - `actor`: an actor, of the `actor_kinds`, optional, each given once. Absent, of any kind;
    - `member`: a household that is a member of a body of the kind of actor `actor_kind`, as a canon of a chapter or a member of a village community is.

  A kind of holder is given once, and a body once among the members. A tenure open to households is not open to the members of a body as well, since they are households. Absent, any household or actor may hold under it. A tenure with `statuses` is open to households or to the members of a body.
- `objects`: the kinds of object held under it, at least one, each given once: `parcel`, a parcel; `dwelling`, a dwelling or a part of a building, down to a room, measured by floor area; `rural-unit`, a rural unit held whole, as a lord holds a manor; `land`, an area of one kind of land in a rural unit; `facility`, a facility or place of business on another's land; `office`, an office or a share of one, counted in days of the year; `place`, a place in a body; `levy`, the right to collect a levy; or `monopoly`, the right to make and sell a good in one place. A tenure of offices is the tenure of some office filled by holding ([Offices](#offices)).
- `superior`: whom a holding under it is held of, an object whose `kind` is one of:
    - `none`: no one, as full ownership is held;
    - `any`: the holder of the holding it is held of, whoever that is, as a lease or a sublet is held of a landlord;
    - `actor`: an actor of the kind of actor `actor_kind`, as a fief is held of a lord. A body that is a superior has a head ([Rules of a body](#rules-of-a-body)), who regrants its holdings in hand;
    - `joint`: actors that hold it jointly, as two lords share one place: `superiors`, at least two, each with `actor_kind`, a kind of actor given once, and `share`, its share in thousandths, from 1 to 999, the shares coming to 1000. A body among them has a head.
- `term`: how long a holding under it lasts, an object whose `kind` is one of `heritable`, for ever, passing to the holder's heirs; `lives`, for a number of `lives`, at least 1, as a lease for three lives; `years`, for `years`, at least 1, from the [mark](#marks) `start`, optional, a mark of the calendar, or from the day it is granted if absent; `will`, at the superior's will, for a tenure with a superior; `office`, while the holder holds the [office](#offices) `office`, as a house lot granted with a post; `service`, while the holder does the service the holding owes, for a tenure from whose holdings a [labour obligation](#labour-obligations) arises; or `night`, by the night, for a tenure of dwellings alone, as a bed in an inn is held;
- `keeps`: optional, for a term that ends other than by the night. What the holder keeps at the end of the term, as the planter of a vineyard kept half of it: `share`, the share of the object in thousandths, from 1 to 1000, and `tenure`, another tenure, open to every kind of object this one is, under which the holder then holds it. Absent, nothing;
- `rights`: optional. The holder's rights, giving at least one. Each is a flag, optional and false if absent, which may take a [switched value](#switched-values):
    - `sell`: to sell the holding ([M40](mechanisms.md#m40-transfer-of-a-holding));
    - `sublet`: to let it to another, who holds of the holder;
    - `pledge`: to pledge it as security for a loan ([M49](mechanisms.md#m49-security-and-default));
    - `bequeath`: to leave it by will, for a term that outlasts the holder, which is heritable, for lives beyond one, or for years;
    - `surrender`: to give it up to the superior, for a tenure with a superior;
    - `seizable`: whether a creditor may seize it, by the `seizure` step of a [rule of default](#rules-of-default) ([M49](mechanisms.md#m49-security-and-default)).

  And `divide`, optional, to divide the holding: an object with `floor`, optional, the size below which a part may not fall, an object whose `kind` is `area`, of a tenure of objects with an area, which are parcels, dwellings, rural units and land, with `at_least`, in square metres; `assessment`, where the [assessment](#assessment) assesses holdings, with `at_least`, in the assessment's unit; or `frontage`, of a tenure of parcels, with `at_least`, in metres of frontage. Each `at_least` is at least 1. Absent, it may not be divided.
- `sale`: optional, for a tenure whose holders may sell under some value of `sell`. The conditions on a [sale](#sale) of a holding under it ([M40](mechanisms.md#m40-transfer-of-a-holding)), giving at least one of:
    - `consent`: the superior's consent to a sale, for a tenure with a superior, as a lord's licence to alienate was: `refused`, the share of sales it refuses, in thousandths from 1 to 999, since a superior that refuses every sale is a tenure without the right to sell. Not for a tenure held of a body whose [rules](#rules-of-a-body) give the consent it gives to a transfer, which is the body's consent;
    - `licence`: a flag, false if absent, which may take a [switched value](#switched-values): whether an actor that buys a holding under it needs a licence from its overlord, as a religious house needed one to acquire land, for a tenure open to actors. A licence false under every value is refused, since it is never needed.
- `portion`: optional, for a tenure of offices. The goods an actor gives the holder of an office held under it, from the stock of one of its funds, for each day of the year that the holder's share covers, as a temple gave a prebendary rations for the days of the prebend: `fund`, a [fund](#funds) of each kind of actor with an office filled by holding under the tenure; and `goods`, at least one, each with `good`, a good that is not a flow good, given once, and `quantity`, at least 1, in thousandths of the good's unit or in items.
- `capital`: optional, for a tenure held of any holder or of one kind of actor, and not by the night. The capital the superior supplies at entry, such as seed, a plough team, a flock or a boat, which the holder returns in number at the end of the holding, as in a lease with stock:
    - `goods`: at least one, each with `good`, a good that is not a flow good, given once; `quantity`, at least 1, in thousandths of the good's unit or in items; and `allowed`, optional, the share of it that the holder may lose in each year held without making it good, in thousandths from 1 to 999. Absent, none.
    - `shortfall`: optional, `holder` if absent. Who makes good what is lost beyond what is allowed: `holder`, who owes it to the superior as an obligation in each good that is short, due on the day the capital is returned; or `superior`, who bears the loss. Where the superior bears it, no loss is allowed, since an allowance would change nothing.

  A household that is the superior supplies the capital from its own stock, and an actor from the stock of its fund that receives the dues and rents of the holdings under the tenure ([Funds](#funds)), to which the capital returns. A tenure held of a kind of actor therefore has such a fund in that kind.
- `upkeep`: optional, `holder` if absent, for a tenure of parcels, dwellings, rural units or facilities, which carry buildings. Who bears the upkeep of the buildings on the object: `holder`; `superior`, for a tenure with a superior; or `creditor`, a creditor in possession of the holding ([M49](mechanisms.md#m49-security-and-default)) while there is one, and the holder otherwise, for a tenure whose holdings may be pledged under some value of that right.
- `levies`: optional, `holder` if absent. Who bears the levies charged on the object ([M42](mechanisms.md#m42-levy)) other than its dues, such as a land tax or a tithe, written as `upkeep` is.
- `forfeiture`: optional, for a tenure with a superior. When a holding under it is forfeit, falling in hand to the superior, giving at least one of:
    - `arrears`: the terms of its dues ([M42](mechanisms.md#m42-levy)) left unpaid, at least 1;
    - `disuse`: the years for which the object is left unused, at least 1, as land left untilled or a house left empty;
    - `absence`: the holder's absence from the settlement, with `years`, at least 1, and `substitute`, optional, false if absent: true where a member of the household who stays holds the holding for the absent holder and does what it is held for, so that it is forfeit for absence only when the whole household is gone;
    - `act`: the superior's act, under a switch: the `switch` and its `values`, written as a [condition](#conditions)'s are, under which the superior may take the holding back, as a ruler resumed the grants of an earlier reign. Not for a term at the superior's will, under which it may do so at any time.
- `regrant`: optional, for a tenure with a superior. The regrant rule: how the superior regrants a holding in hand, one that has fallen to it by forfeiture, surrender, the end of its term or the want of an heir. A body's head applies it for the body ([Rules of a body](#rules-of-a-body)). It may take a [switched value](#switched-values), as a decree opened vacant land to any taker. An object whose `kind` is one of:
    - `heir`: to the heir of the last holder ([M41](mechanisms.md#m41-succession)), for a tenure that is not heritable, as a holding for a life was regranted to the holder's son: `levy`, optional, the charge the heir pays to enter, a [levy on a succession](#levies-on-events) to holdings of the tenure ([M42](mechanisms.md#m42-levy)), none if absent; and `refused`, optional, the share of heirs the superior refuses, in thousandths from 1 to 999, none if absent. A holding refused stays in hand;
    - `least`: to the member of the body that is its superior with no land, or else with the least, for a tenure held of a body of holders whose members hold under a tenure of land, and open to households or to the members of that body;
    - `service`: to one who will do the service, for a tenure from whose holdings a [labour obligation](#labour-obligations) arises;
    - `let`: let under the tenure to whoever will pay its dues, with `lowered`, optional: while it stays vacant, its dues are lowered each year by `step`, in thousandths of them from 1 to 1000, until they reach `floor`, the share of them below which they are not lowered, in thousandths from 0 to 999. Absent, they are not lowered;
    - `bid`: to the highest bidder, for a tenure for years or for lives, as the farm of a revenue was let;
    - `taker`: open to any taker once it has stayed in hand for `years`, at least 1, as deserted land was given to whoever would till it;
    - `kept`: kept in hand and worked, as a demesne was, with `by`, an object whose `kind` is `service`, by the days of the labour obligation `obligation`, used on its creditor's holdings worked in hand and owed to the superior; `hire`, by workers on the [term of hire](#terms-of-hire) `hire`, which is not retained; or `lessee`, by a lessee holding under the tenure `tenure`, another tenure, open to every kind of object this one is, and held of any holder or of a kind of actor this one is held of, where a tenure held of any holder may be in the hand of an actor of any kind.

  Absent, a holding in hand stays in hand, unworked.
- `succession`: optional, for a tenure open to households whose term outlasts the holder, which is heritable, for lives beyond one, or for years. The rule of [succession](#succession) for a holding under it when its holder dies ([M41](mechanisms.md#m41-succession)), which comes before the rule for the estate, giving at least one of:
    - `passes`: how the holding passes, an object whose `kind` is `whole`, to one `heir`, `eldest`, the eldest child, or `eldest-son`, the eldest son; or `divided`, among the heirs by their shares, down to the floor of the tenure's right to `divide`, for a tenure with that right. Absent, it passes as the estate's rule passes the estate: divided among the heirs who share the estate where the tenure gives the right to divide, and otherwise whole to the eldest of them.
    - `age`: the least age in years, at least 1, of an heir who may hold it.
    - `minority`: for a rule with an age, how the holding is held while the heir is under it, an object whose `kind` is `wardship`, the superior takes the holding's net revenue until the heir is of age, for a tenure with a superior, with `sale`, optional, the sum, at least 1, in base units of the money of account, for which the superior may sell the right, absent if it may not; or `substitute`, the `widow` takes a share of the holding, in thousandths from 1 to 999, and a substitute holds the rest until the heir is of age. Absent, an heir under the age is passed over.
    - `serves`: optional, false if absent. Whether the heir must be able to do the service the holding owes, for a tenure from whose holdings a [labour obligation](#labour-obligations) arises.
    - `approval`: the superior's approval of the heir, for a tenure with a superior: `refused`, the share of heirs it refuses, in thousandths from 1 to 999.

What a holding is held for is written where it is owed, once. Its dues are levies ([M42](mechanisms.md#m42-levy)) on the holdings of the tenure; a service is a [labour obligation](#labour-obligations) that arises from them and passes with the holding; an office held with it is a term of `office`; and membership of a body is a holder of `member`, while a body whose members are the holders under a tenure names the tenure as its members ([Kinds of actor](#kinds-of-actor)). The pay of an office held under a tenure, other than its portion, is the office's own: the yield of land that goes with it is a term of hire whose attached income is a holding, and a share of what it collects is its share ([Offices](#offices)).

Some ways a holding is lost are written elsewhere, once. A holding held while an office is held ends with the office, by its term of `office`, and one held while a service is done ends when it is not, by its term of `service`. Where the days of a labour obligation that arises from a holding are not served, the obligation's `default` of `forfeit` forfeits it ([Labour obligations](#labour-obligations)). A member's holding forfeit for a failure of joint liability falls in hand to the body, by the body's `joint` ([Rules of a body](#rules-of-a-body)). A holding whose holder dies with no heir qualified to hold it falls in hand to its superior, which regrants it by the tenure's regrant rule, and one held of no one, other than a [place in a body](#rules-of-a-body), passes with the rest of an estate without an heir ([M41](mechanisms.md#m41-succession)).

### Kinds of owner

A holding or an establishment's premises held by an ordinary household is open in the city document: ordinary households are never in it, so the holding names a kind of owner, such as owner-occupied or let by a private landlord, and populating a run assigns ordinary households to it ([upper-layers.md](upper-layers.md#holdings)). A kind of owner has:

- `id`;
- `lets`: optional, false if absent. True where the household that holds the object lets it to others rather than occupying it, as a private landlord does. Some tenure is then held of any holder, so that the others can hold of it.

### Assessment

The assessment is a number attached to a holding or a household, stated in money or in a good, set by a survey and unchanged until the next ([M39](mechanisms.md#m39-assessment)). Dues, levies, labour obligations, offices and the keys of bodies read it in place of the real yield or wealth, and sums of it are kept for each holder, each body or rural unit, and each actor. A ruleset has at most one. The numbers themselves are not part of the ruleset. The assessment has:

- `denomination`: what it is stated in, an object whose `kind` is `money`, in base units of the money of account; or `good`, a `good` that is not a flow good, in thousandths of its unit or in items. This is the assessment's unit, in which every number of the assessment is written, as are a floor of division and the unit of a labour obligation's base that are written in it.
- `survey`: the survey rule, how a survey sets the numbers, each read as things stood at the end of the last completed year, an object whose `kind` is one of:
    - `yield`: a holding's area of each kind and grade of land times the rated yield of a hectare of it, as fields were rated in rice, with `rates`, at least one, each with `land`, a [kind of land](#kinds-of-land); `grade`, optional, a [grade](#land-use) of land, absent for land of the kind whose grade has no rate of its own; and `rate`, at least 1, the assessment of a hectare. No two rates are for the same kind and grade. Land with no rate, and an object with no land, are assessed at nothing;
    - `value`: a holding's value by the [price rule](#the-price-rule);
    - `wealth`: a household's wealth, movables included, as a census of citizens or a parish's assessment for a tax on wealth took it.

  A survey of yield or of value assesses holdings, and a holder's assessment is the sum of its holdings'. A survey of wealth assesses households, so a holding has none, and a household's assessment is its assessed wealth. A value and a wealth are sums of money, so a survey of either is in money.
- `surveys`: optional. When a survey is made during a run, an object whose `kind` is one of:
    - `every`: at intervals, with `intervals`, at least one, tried in order, the interval being the first whose kinds of settlement include the settlement's. Each has `settlement_kinds`, optional, the kinds of settlement it applies to, each given once, and `years`, at least 1. Only the last has no kinds of settlement, so that every settlement has an interval, and none applies only where an earlier one also does, the kinds each lists being compared as sets;
    - `command`: when an actor or the player commands one;
    - `switch`: when the switch `on` takes one of its values, an object with `switch` and `values` written as a [condition](#conditions)'s are.

  Absent, none is made, as a quota outlived its survey. The holders of the [offices](#offices) that assess make the surveys, so where surveys are made some office assesses, and an office assesses only where they are made.
- `cost`: optional, for an assessment with surveys. The officers' days a survey takes for each hundred holdings or households it assesses, at least 1, worked by the holders of the offices that assess.
- `new_land`: optional, for a survey of yield or of value. The years, at least 1, for which land newly made or reclaimed is spared before it is assessed. Absent, it is assessed at the next survey.
- `official`: optional. The [kinds of actor](#kinds-of-actor), each given once, each of whose actors has a second, official figure, fixed by its overlord, that sets what the actor owes upward in place of the sum of its assessments, as a domain's official yield did.
- `bands`: optional. The bands into which a holder's total falls, as a household's grade did: scales, at least one, tried in order, the scale being the first whose kinds of settlement include the settlement's. Each has `settlement_kinds`, optional, each given once, and `bands`, at least one, lowest first, each with an `id`, given once in the scale, and `at_least`, the least total in the band. The first band's `at_least` is 0, so that it holds those with no assessed property, and each later band's is higher than the one before. Only the last scale has no kinds of settlement, and none applies only where an earlier one also does.

What reads the assessment names it where it reads it, and needs what it reads. A body's `key` of `assessment` or `band` ([Rules of a body](#rules-of-a-body)), a labour obligation's base by a holding's `assessment` and a community's allotment by `assessment` or `band` ([Labour obligations](#labour-obligations)), and a floor of division by `assessment` each need an assessment; a band needs bands; and a holding's assessment needs a survey of yield or of value. A community's total fixed at a past assessment and unchanged since is the total of an apportioned levy ([M42](mechanisms.md#m42-levy)), and a sum owed upward for each unit of an actor's official figure is the amount of a remittance ([M45](mechanisms.md#m45-remittance)).

### The price rule

The price rule gives a holding's value: the price at which it is sold, since holdings have no market and no moving price ([M40](mechanisms.md#m40-transfer-of-a-holding)); the value at which it counts in its holder's wealth; and its assessment under a survey of value. It is an object whose `kind` is one of:

- `area`: a sum for each hectare of the area of a holding of an object with an area, with `rates`, at least one, tried in order, the value being at the first whose conditions hold. Each has `objects`, optional, [kinds of object](#tenures) with an area, each given once; `state`, optional, the state of the object, `built`, `ruined` or `bare`; `settlement_kinds`, optional, each given once; and `money`, at least 1, in base units of the money of account for a hectare. Only the last rate has no condition, so that every such holding has a value, and none applies only where an earlier one also does, the kinds each lists being compared as sets. A holding of an object with no area has no value under it.
- `purchase`: `years`, at least 1, the years' purchase of the holding's net return in the last completed year.

### Sale

A holding is sold at its value by the [price rule](#the-price-rule), where its tenure gives the holder the right to `sell`, on the conditions of the tenure's `sale` ([M40](mechanisms.md#m40-transfer-of-a-holding)). Who may buy it is who may hold under the tenure, by its `statuses` and `holders`, and whether it is sold in parts is whether it may be divided, by its right to `divide`. A body of holders' consent to a holding passing to a newcomer is the body's rule of entry ([Rules of a body](#rules-of-a-body)). Other sellers than the owners of empty property, and buyers, are not stated here: a household sells at the selling step of its recourse ([M50](mechanisms.md#m50-recourse)) and an actor by its fund's deficit rule, and a household buys at an `asset` rung of its [ladder of wants](#ladders-of-wants) and an actor at the `buy` step of its fund's surplus rule ([Funds](#funds)). Offers and bids are gathered each month within a settlement or rural unit, and a holding offered goes first to those with first refusal, at its value.

`first_refusal` is those who have first refusal, in order, at least one, each given once: `kin`, the seller's kin; or `neighbours`, the holders of the holdings that adjoin it, as under the Song, kin first and then neighbours. Some tenure's holders may sell under some value of `sell`. Absent, no one has first refusal.

`empty_property` is the owners who offer vacant lots, ruins and buildings that stand empty, so that others can build there or live there. It has `months`, at least 1, for which a building has stood empty before its owner may offer it, while the owner of a vacant lot or a ruin may offer it at once; and `share`, the share of those owners who offer their property each month, in thousandths from 1 to 1000. An owner who is building on the plot, or means to build a home there, does not offer it, except while the work is stopped for want of money. The [price rule](#the-price-rule) is of the kind `area`, since a purchase of net return would give an empty property no price, and the holders under some tenure of parcels or dwellings may sell under some value of `sell`. Absent, an owner sells only where another rule makes it a seller.

### Grants

A grant passes a holding without price from an actor's land in hand, or from land an act has made, to a household ([M40](mechanisms.md#m40-transfer-of-a-holding)). A holding in hand let to whoever will pay its dues, let to a bidder or opened to any taker is regranted by its tenure's [regrant rule](#tenures), so grants are only those the regrant rule does not make. A grant has:

- `id`;
- `actor`: the [kind of actor](#kinds-of-actor) that grants it.
- `land`: the [kind of land](#kinds-of-land) granted.
- `area`: the area granted, in square metres, at least 1, for a grant other than of land made, which is of the area made.
- `tenure`: the [tenure](#tenures) under which the grantee holds it: a tenure of land open to households, and held of no one, of any holder or of the kind of actor that grants it.
- `occasion`: optional. When the grant is made, an object whose `kind` is one of:
    - `foundation`: at the foundation of a settlement by an actor of the kind ([M53](mechanisms.md#m53-foundation)), which founds with some [foundation template](#foundations), to each settler household whose head holds one of the `statuses`, optional, each declared and given once, each holding property and admitted by the tenure, as a colony gave a horseman more land than a foot soldier. Absent, to every settler household, so the tenure is open to every status that holds property. A settler takes the first such grant of the kind of actor that applies, so no grant at a foundation applies only where an earlier one by the same kind also does, the statuses each lists being compared as sets;
    - `office`: to the holder of the [office](#offices) `office`, an office of the kind of actor, as a house lot went with a post. Some status that holds property is open both to the office, by its `offices`, and under the tenure;
    - `made`: to whoever made the land, from the actor's land in hand, as new fields became their reclaimer's. Some [conversion of land](#conversions-of-land) makes land of the kind.

  Absent, the grant is made on the occasion of whatever names it: a [transition](#transitions), the exit of a [kind of institutional household](#kinds-of-institutional-household), or the return from a [campaign](#campaigns). A grant without an occasion must be named by at least one of these, and only grants without an occasion may be named this way.

### Succession

Succession divides what a household head leaves at death: holdings, money, goods, bonded persons, shares, claims and debts ([M41](mechanisms.md#m41-succession)). A holding passes by its tenure's rule of [succession](#tenures), where it has one, and otherwise, with the rest of the estate, by the first rule of `succession` that applies to the household. A holding passes to an heir only where its tenure's term outlasts the holder, and goes in the free part only where the tenure gives the right to `bequeath` it. Whether it may be divided, and down to what size, is the tenure's right to `divide`.

Some of what passes at a death is written elsewhere, once. A person under a [bond](#bonds) whose master may `bequeath` it passes with the estate, and a manumission by will is a [transition](#transitions) prompted by `master-death`. Where the free part goes, by the class's preferences, is a [gift](#gifts-and-offerings) of the free part of an estate, whose shares divide it among kinds of actor, and a charge on a succession is a levy on an event ([M42](mechanisms.md#m42-levy)).

`succession` is the rules for estates, at least one, tried in order, the rule being the first whose conditions the household meets. A household of a class can come to a rule if the rule applies to some household of the class to which no earlier rule applies. The earlier rules that name the class or none apply to every household of the class if one of them names no status, and otherwise to each household whose head holds a status that one of them names. A head holds a status of each dimension, among those the class is open to and whose holder may head a household, so a household escapes the earlier rules if, in each dimension, its head may hold a status that none of them names. It comes to the rule if, besides, the rule names the class or none, and names no status or such a status. A rule has:

- `statuses`: optional. Statuses, each declared and given once, of which the household's head holds one. A status whose holders live in their master's household is refused, since none of them heads a household: a bondable status whose bond does not let the person live apart.
- `classes`: optional. [Classes](#classes), each declared and given once, of which the household is in one. Where the rule also gives statuses, some class it names is open to some status it names: the class names that status, or names no status of its dimension.
- `children`: how the children share what the head leaves, after the free part, an object whose `kind` is one of `eldest`, the eldest child takes it whole; `eldest-son`, the eldest son takes it whole; `sons`, the sons share it equally; and `all`, all the children share it equally. `sons` and `all` have `eldest`, optional, the extra share of the eldest, in thousandths of a child's share, at least 1, as 1000 gives the eldest a double share, and none if absent.
- `provisions`: optional. What an heir takes in place of a share by `children`, each with:
    - `heir`: whom it is for, an object whose `kind` is `spouse`, the head's spouse, given once among the provisions; or `child`, a child who holds one of `statuses`, at least one, each declared and given once, none in an earlier provision;
    - `takes`: what it gives, an object whose `kind` is `life`, a `share`, in thousandths from 1 to 1000, of the estate left after the free part, held for life and then reverting to the heirs by `children`; or `support`, keep for life that the other heirs owe. A child's share for life is held together by all the children who hold the provision's statuses, which hold property, and the shares for life of a rule come to at most 1000.
- `free`: optional. The free part, the share of the estate the head may leave to actors and purposes, in thousandths from 1 to 1000, which goes by the gift of the free part that the household's class gives. Absent, none.
- `adoption`: optional. The adoption of an heir by a head with no child, who moves to the adopting household: `rate`, the share of heads with no child who adopt each year, in thousandths from 1 to 1000; and `of`, at least one, each given once, in order of preference, `younger-son`, a younger son of another household whose head holds the same statuses, or `son-in-law`, a daughter's husband.
- `undivided`: optional, for children who share the estate. How long the heirs first hold it undivided, as one household, an object whose `kind` is `years`, for `years`, at least 1; or `chance`, until a yearly chance of division falls, with `rate`, the share of undivided estates divided each year, in thousandths from 1 to 1000. Absent, it is divided at once.
- `master`: optional. The former master's share of a freed person's estate, as a patron's was, in thousandths from 1 to 1000, taken before the free part. Absent, none. It is for a rule with statuses, each of which a [transition](#transitions) from a bondable status gives, as its `to` or among its `also`, so that its holders have a former master.
- `portion`: optional. What a child takes from the household at marriage, as a dowry: `to`, the children who take one, `daughters`, `sons` or `all`; `share`, the share of the household's wealth at the marriage, in thousandths from 1 to 999; `counted`, optional, false if absent, whether it is counted against the child's share of the estate; and `kept`, optional, false if absent, whether a daughter's portion stays her own and passes to her children rather than to her husband's household, for portions to daughters or to all children. Absent, a child takes nothing at marriage.
- `payment`: optional. The payment the household makes to the bride's household at a son's marriage, as a bride-price was, with `money`, the sum, at least 1, in base units of the money of account. The household makes it at the `marriage` rung of its [ladder of wants](#ladders-of-wants), so some class whose households can come to the rule has a ladder, its own or a grade's, with that rung. A class has such a rung only where some rule that its households can come to gives a payment.
- `division`: optional. The division of a household among its sons in the head's life, for children who share the estate: `band`, an assessment [band](#assessment), declared in at least one scale; and `rate`, the share of households in the band or a higher one that divide each year, in thousandths from 1 to 1000. A household's band is in the scale that applies to its settlement, and where that scale has no band `band`, no household there divides. Absent, none divides in life.
- `debts`: optional, `estate` if absent. How far the head's debts pass to the heirs: `full`, in full, or `estate`, only as far as the estate goes.
- `no_heir`: where an estate without an heir goes, other than its holdings with a superior, which fall in hand to the superior, and its other [places in bodies](#rules-of-a-body), which return to the bodies: an object whose `kind` is `body`, the body of the head's status, for a rule with statuses, each with a `body`; `actor`, an actor of the [kind](#kinds-of-actor) `actor_kind`, as the ruler; or `master`, the head's former master, for a rule with statuses that have one, as for `master`. Every rule gives one, so no money, goods or holdings leave the run.
- `claim`: optional. A superior's claim on the goods of a head who leaves no heir living in the household, as a lord's on a serf's: an heir who lives apart is passed over, and the money and goods go to the actor of the kind of actor `actor_kind` of whom the head holds. It is for a rule with statuses, and some tenure held of that kind and open to households is open to one of them.

Only the last rule has no condition, so that every household has a rule, and no rule applies only where an earlier one also does, the statuses and classes each lists being compared as sets.

### Checks

Loading checks the section in this order, and reports the first failure, naming the field:

- Each tenure, in the order of its fields: its statuses are at least one, each declared and given once, an open status holds property, and a tenure with statuses is open to households or the members of a body; its kinds of holder are each given once, an actor's kinds of actor are declared and given once, a member's kind of actor is a body, given once, and a tenure open to households is not open to members; its objects are at least one, each given once, and a tenure of offices is the tenure of some office filled by holding; its superior is a declared kind of actor, a body with a head, and joint superiors are at least two kinds, each declared and given once, a body with a head, with shares from 1 to 999 that come to 1000; its term in lives or years is at least 1, from a declared mark, a term at will has a superior, a term of office names a declared office, a term of service is of a tenure from whose holdings a labour obligation arises, and a term by the night is of dwellings alone; what the holder keeps is for a term that ends other than by the night, a share from 1 to 1000, under another declared tenure open to every kind of object this one is; its rights give at least one, their switches are declared, as for any switched value, a holding is left by will only under a term that outlasts the holder, and given up only to a superior, and a floor of division is at least 1, of area only for a tenure of objects with an area, of frontage only for one of parcels, and of assessment only where the assessment assesses holdings; its conditions of sale are of a tenure whose holders may sell under some value, give at least one condition, a superior's consent only for a tenure with a superior and not held of a body whose rules give its consent, refusing a share from 1 to 999, and a licence only for a tenure open to actors, its switch declared, as for any switched value, and true under some value; and its portion is of a tenure of offices, from a fund of each kind of actor with an office filled by holding under it, of goods at least one, each declared, not a flow good and given once, in a quantity of at least 1; its capital is of a tenure held of any holder or of a kind of actor that declares a fund receiving the dues and rents of its holdings, not by the night, of goods at least one, each declared, not a flow good and given once, in a quantity of at least 1, with an allowance from 1 to 999, and with none where the superior bears the shortfall; its upkeep is of a tenure of objects that carry buildings; the upkeep and the levies are borne by the superior only for a tenure with one, and by a creditor in possession only for one whose holdings may be pledged under some value; its forfeiture is of a tenure with a superior and gives at least one condition, each at least 1, and the superior's act is under a declared switch, as for any condition, for a term other than at will; and its regrant rule is of a tenure with a superior, its switch declared, as for any switched value, and under each value of it an heir's is of a tenure that is not heritable, refusing a share from 1 to 999, the least landed member's is of a tenure held of a body of holders whose members' tenure is a tenure of land and that is open to households or to the members of that body, a regrant for service is of a tenure from whose holdings a labour obligation arises, a letting's step is from 1 to 1000 and its floor from 0 to 999, a bid is for a tenure for years or lives, a taker's years are at least 1, and a holding kept is worked by a declared labour obligation used on holdings worked in hand and owed to the superior, by a declared term of hire that is not retained, or by a lessee under another declared tenure, open to every kind of object this one is and held of any holder or of a kind of actor this one is held of, or of anyone for a tenure held of any holder; and its succession is of a tenure open to households whose term outlasts the holder, gives at least one rule, divides a holding only under a tenure with the right to divide, gives an age of at least 1, a minority only with an age, a wardship only under a tenure with a superior and sold for at least 1, a widow's share from 1 to 999, requires service only of a tenure from whose holdings a labour obligation arises, and needs approval only under a tenure with a superior, refusing a share from 1 to 999.
- Each kind of owner that lets: some tenure is held of any holder.
- The assessment, in the order of its fields: its good is declared and not a flow good; a survey of yield gives at least one rate, each of a declared kind of land and a declared grade, at least 1, none for the same kind and grade as another, and a survey of value or of wealth is in money, and one of value has a price rule; its intervals are at least one, only the last without kinds of settlement, none applying only where an earlier one also does, their kinds given once and their years at least 1, and its switch is declared, as for any condition; where surveys are made some office assesses; its cost is at least 1, for an assessment with surveys; its new land is spared at least 1 year, under a survey of yield or of value; its official kinds of actor are declared and given once; and its scales are at least one, only the last without kinds of settlement, none applying only where an earlier one also does, their kinds given once, and each with at least one band, the first at 0, each later one higher, and no identifier given twice in the scale.
- The price rule: its rates are at least one, only the last without a condition, none applying only where an earlier one also does, their kinds of object with an area and given once, their kinds of settlement given once and their sums at least 1; and its years' purchase is at least 1.
- First refusal: it names at least one, each given once, and some tenure's holders may sell under some value.
- Empty property: months of at least 1 and a share from 1 to 1000; the price rule is of the kind `area`; and the holders under some tenure of parcels or dwellings may sell under some value.
- Each grant, in the order of its fields: its kind of actor is declared; its kind of land is declared; its area is at least 1, and given exactly where it is not of land made; its tenure is declared, a tenure of land open to households, and held of no one, of any holder or of the kind of actor that grants it; its statuses at a foundation are declared, given once, hold property and are admitted by the tenure, and a grant at a foundation without statuses is under a tenure open to every status that holds property, and no grant at a foundation applies only where an earlier one by the same kind of actor also does; its office is declared, an office of the kind of actor, and open to some status that holds property and is open under the tenure; land made is of a kind that some conversion of land makes; and a grant without an occasion is named by a transition of `society.json` or the exit of a kind of institutional household of `work.json`.
- The rules of succession: they are at least one, and each, in the order of its fields, is without a condition only if it is the last and does not apply only where an earlier one also does; its statuses are declared and given once, and none is a bondable status whose bond keeps the person in the master's household; its classes are declared and given once, and with statuses, some class it names is open to some status it names; the eldest's extra share is at least 1; its provisions give the spouse at most once, and a child's statuses are at least one, declared, given once and in no earlier provision, holding property for a share for life, and a share for life is from 1 to 1000, the shares for life together at most 1000; its free part is from 1 to 1000; its adoption's rate is from 1 to 1000 and it names at least one to adopt, each given once; an undivided estate is one that children share, for years at least 1 or at a rate from 1 to 1000; the former master's share is from 1 to 1000, of a rule whose statuses are each given by a transition from a bondable status; a portion is a share from 1 to 999, kept by a wife only where daughters take one; a payment is at least 1 and made at a `marriage` rung of some class whose households can come to the rule; division in life is of an estate that children share, by a band declared in some scale of an assessment with bands, at a rate from 1 to 1000; an estate without an heir goes to the body of statuses that each have one, to a declared kind of actor, or to the former master of statuses that each have one; and a claim names a declared kind of actor, is for a rule with statuses, and is made by the superior of some tenure open to households and to one of them.

The rules of succession that the `marriage` rungs of the ladders of wants of `society.json` read are resolved against this section by the final pass described under [References between sections](#references-between-sections): each such rung, of a class or of a grade, needs a rule that gives a payment and that the class's households can come to. The tenures that the other sections name are resolved by the same pass: the tenures of the holdings that classes' tests require, each open to households, and a tenure by the night that is open to households where a dwelling share is let by the night, in `society.json`; the tenures of attached incomes, each open to households, and of the holdings from which labour obligations arise, each with a superior where the obligation's default forfeits the holding, in `work.json`; and the tenures of the holders who are the members of a body, each open to households who are not yet members, by a way into the body that does not lead back to its own tenure, and, for a body that reallots land, a tenure of land, and for one whose joint liability forfeits a member's holding to it, held of any holder or of the body, of the land a body lets, each held of any holder or of the body, of the holdings whose dues and rents a fund receives, each held of any holder or of the fund's kind of actor, and of offices filled by holding, each a tenure of offices, in `actors.json`. So are the grants that the other sections name, each a grant without an occasion: those that transitions give, each with a tenure open to the statuses the transition gives, in `society.json`; and those made to members who leave kinds of institutional household, each to a leaver who stays in the settlement, with a tenure open to the status of the bond a leaver enters, which holds property, and, for a leaver who enters no bond, where the kind names its members' statuses, to one of them that holds property, in `work.json`. A tenure open to statuses is open to a status unless its list closes the status, or opens only other statuses of the status's dimension. A tenure is held of a kind of actor if its superior is that kind or one of its joint superiors. So is the assessment that the other sections read: labour obligations' bases by a holding's assessment, each needing an assessment of holdings, and communities' allotments by assessment or band, in `work.json`; and bodies' keys by assessment or band, and offices that assess, each needing an assessment with surveys, in `actors.json`. A band needs bands. The kinds of settlement of the assessment's intervals and scales and of the price rule's rates are references to a section not yet part of the format. The levies that heirs pay to enter under regrant rules are resolved against [`levies.json`](#levies-and-transfers) by the same pass, each a levy on a succession to holdings of the tenure, and so are the rules of tenures that need levies: a tenure whose holdings are forfeit for arrears, or let under a regrant rule to whoever pays their dues, needs a [due](#dues) charged on every holding of the tenure or on single holdings; and one whose levies the superior or a creditor bears needs a direct or apportioned levy charged on holdings. A direct or apportioned levy is charged on holdings when a direct levy's rate is on an assessment of holdings, or when the households' shares of an apportioned levy are by frontage or by an assessment of holdings, by its own key or its body's. So is where the free part of each rule of succession goes: each class whose households can come to a rule that leaves a free part, as for a payment at a marriage, gives a [gift](#gifts-and-offerings) of the free part. The creditors in possession are resolved against [`credit.json`](#credit-and-deficit) by the same pass, each needing a [rule of security](#rules-of-security) that hands a holding to the creditor, and so are the tenures whose holdings may be seized, each needing a [rule of default](#rules-of-default) that seizes holdings. The tenures and kinds of owner of holdings and establishments in the city document are resolved when a city is validated against the ruleset ([validation.md](validation.md#ruleset-keys)).

## Levies and transfers

`levies.json` holds the section of levies and transfers:

- `levies`: optional. The [levies](#levies) ([M42](mechanisms.md#m42-levy)).
- `compulsions`: optional. The [compulsory purchases and sales](#compulsory-purchases-and-sales) ([M43](mechanisms.md#m43-compulsory-purchase-and-sale)).
- `monopolies`: optional. The [monopolies of goods](#monopolies-of-goods) ([M44](mechanisms.md#m44-monopoly-of-a-good)).
- `remittances`: optional. The [remittances](#remittances) ([M45](mechanisms.md#m45-remittance)).
- `distributions`: optional. The [distributions](#distributions) ([M46](mechanisms.md#m46-distribution)).
- `gifts`: optional. The kinds of [gift](#gifts-and-offerings) ([M47](mechanisms.md#m47-gift-and-offering)).

Loading checks the section after the section of holdings: levies, which name the kinds of actor, their members, keys and heads, offices, funds and charges of `actors.json`, the kinds of establishment and terms of hire of `work.json`, the keys, statuses, classes, dwelling shares, bonds and transitions of `society.json`, the tenures, the assessment and its bands and the price rule of `holdings.json`, the kinds of store, forms of market, kinds of leg, kinds of gateway and modes of carriage of `markets.json`, the crops, herds, kinds of land, grades and recipes of `production.json`, the marks of the calendar, the switches of `time.json`, the rate tables of `money.json` in their terms, and the goods of `goods.json` in their terms, rates, events and schedules; and then compulsory purchases and sales, which name the kinds of actor, bodies and funds of `actors.json`, the kinds of institutional household of `work.json`, the bands of the assessment of `holdings.json`, the kinds of store, forms of market, kinds of gateway and price rules of `markets.json`, the rate tables of `money.json`, the goods of `goods.json`, the switches of `time.json`, and the levies of this section that commute them, and which the section's levies on a crossing name; and then monopolies, which name the kinds of actor of `actors.json`, the kinds of establishment of `work.json`, the tenures of `holdings.json`, the recipes of `production.json`, the price rules of `markets.json`, the goods and restrictions of `goods.json`, and the compulsory purchases and sales of this section; and then remittances, which name the kinds of actor, offices and funds of `actors.json`, the kinds of institutional household and labour groups of `work.json`, the official figures of the assessment of `holdings.json`, the kinds of store of `markets.json`, the crops of `production.json`, the marks of the calendar, the switches of `time.json`, the rate tables of `money.json` and the goods of `goods.json` in their terms, and the levies of this section; and then distributions, which name the kinds of actor of `actors.json`, the kinds of establishment of `work.json`, the statuses and classes of `society.json`, the crops of `production.json`, the marks of the calendar, the switches of `time.json`, and the goods and needs of `goods.json`, and are supplied by the stockholding rules of `markets.json` and the charges of the funds of `actors.json`; and then gifts, which name the kinds of actor, offices and funds of `actors.json`, the kinds of institutional household of `work.json`, the statuses, classes and ladders of wants of `society.json`, the rules of succession of `holdings.json`, the marks of the calendar, the switches of `time.json`, the goods of `goods.json`, and the gifts before them, and last, the levies of this section on a legacy, which need a gift of a free part. A levy may have a condition, and the parts, settlement and delivery of its terms may depend on a switch, as any obligation's do, and so may its collection; no other field of a levy does. The code is in `crates/tenure-core/src/ruleset/levies.rs`.

```json
{
  "levies": [
    {
      "id": "tithe",
      "actor_kind": "church",
      "base": { "kind": "due", "amount": { "kind": "harvest", "shares": [{ "crop": "wheat", "share": 100 }] } },
      "payee": { "kind": "joint", "payees": [{ "actor_kind": "church", "share": 500 }, { "actor_kind": "abbey", "share": 500 }] },
      "terms": { "denomination": { "kind": "good", "good": "wheat" }, "delivery": { "place": { "kind": "store", "store_kind": "granary" } } },
      "dates": [{ "kind": "mark", "mark": "harvest-time" }],
      "remission": [{ "kind": "loss", "above": 500 }]
    },
    {
      "id": "cens",
      "base": {
        "kind": "due",
        "tenure": "censive",
        "amount": { "kind": "area", "rates": [{ "land": "arable", "grade": "good", "amount": 30 }, { "land": "arable", "amount": 20 }] },
        "new_holdings": 5,
        "arrears": { "penalty": 100, "remedies": "distraint" }
      },
      "terms": { "denomination": { "kind": "money" } },
      "dates": [{ "kind": "mark", "mark": "michaelmas" }]
    },
    {
      "id": "tallage",
      "actor_kind": "commune",
      "base": {
        "kind": "apportioned",
        "community": { "kind": "bodies", "actor_kind": "ward", "key": "households" },
        "total": { "kind": "fixed" }
      },
      "terms": { "denomination": { "kind": "money" } },
      "dates": [{ "kind": "mark", "mark": "michaelmas" }],
      "surcharges": [{ "purpose": { "kind": "collection" }, "share": 50 }],
      "liable": { "key": "town-taille", "residence": "residents" },
      "exemptions": [{ "by": { "kind": "office", "office": "echevin" } }],
      "bounds": { "below": 200, "above": 500 },
      "collection": [
        { "settlement_kinds": ["town"], "way": { "kind": "officers" } },
        { "way": { "kind": "community", "actor_kind": "ward" } }
      ],
      "remission": [{ "kind": "decay", "below": 600 }, { "kind": "switch", "on": { "switch": "dearth", "values": ["declared"] } }],
      "answers": "body"
    },
    {
      "id": "aid",
      "actor_kind": "crown",
      "base": {
        "kind": "direct",
        "payer": { "kind": "household" },
        "rate": { "kind": "band", "sums": [{ "band": "middling", "amount": 240 }, { "band": "greater", "amount": 1200 }] }
      },
      "terms": { "denomination": { "kind": "money" } },
      "occasion": { "kind": "scenario", "event": "knighting-of-the-heir" },
      "liable": { "classes": ["great", "notable"] }
    },
    {
      "id": "heriot",
      "actor_kind": "lord",
      "base": { "kind": "event", "event": { "kind": "succession" }, "rate": { "kind": "best-beast", "goods": ["ox", "sheep"] } },
      "terms": { "denomination": { "kind": "money" } }
    },
    {
      "id": "death-duty",
      "actor_kind": "crown",
      "base": { "kind": "event", "event": { "kind": "estate" }, "rate": { "kind": "estate", "rate": 50 } },
      "terms": { "denomination": { "kind": "money" } },
      "exemptions": [{ "by": { "kind": "kin", "heir": "direct" } }, { "by": { "kind": "estate", "below": 24000 } }]
    },
    {
      "id": "river-toll",
      "actor_kind": "crown",
      "base": {
        "kind": "event",
        "event": { "kind": "passage", "point": { "kind": "leg", "leg_kind": "river" } },
        "rate": { "kind": "load", "rates": [{ "mode": "barge", "amount": 24 }] },
        "payer": "carrier",
        "schedule": [{ "goods": ["wine"], "factor": 2000 }],
        "stations": true
      },
      "terms": { "denomination": { "kind": "money" } }
    }
  ]
}
```

### Levies

A levy is a sum of money or goods owed by rule to a payee, at a rate on a base, on a date or at an event: the rents, dues and levies of the design ([M42](mechanisms.md#m42-levy)). It is declared on the kind of actor that lays it and applies in the jurisdiction of each actor of the kind. Each term it creates rows of the ledger on its terms. A levy has:

- `id`;
- `when`: optional. A [condition](#conditions) under which it creates rows. Absent, it always does.
- `actor_kind`: optional. The [kind of actor](#kinds-of-actor) that lays it. Only a [due](#dues) charged on every holding of a tenure may leave it out: such a due is paid to the superior of each holding, whoever that is, as a household landlord's rent is, and so has no other `payee`, no surcharge for a fund, and no liability by residence, having no jurisdiction.
- `base`: what it is laid on, an object whose `kind` is one of:
    - `due`: a holding, whose holder owes it, and with which it passes at a sale or a death, as a rent, a quit-rent, a share of the crop, a tithe or a land tax is. The base gives the due's own fields, described under [Dues](#dues);
    - `direct`: each liable person, household, establishment or office-holder, on a base that the payer carries, as a poll tax, a licence, a body's dues or a fine is. The base gives the levy's own fields, described under [Direct levies](#direct-levies);
    - `apportioned`: a community, which owes a total that it divides among its members by a key, so that a member's failure, an exemption or a fall in numbers raises what the rest pay. The base gives the levy's own fields, described under [Apportioned levies](#apportioned-levies);
    - `event`: an event of another mechanism, such as a sale, a person's change of status, or a holding or an estate passing, at which it is charged, as an entry fine, a relief or a death duty is. The base gives the levy's own fields, described under [Levies on events](#levies-on-events).
- `payee`: optional. To whom it is paid, an object whose `kind` is one of:
    - `joint`: actors that share it, as two lords share one place's dues: `payees`, at least two, each with `actor_kind`, a kind of actor given once, and `share`, its share in thousandths, from 1 to 999, the shares coming to 1000;
    - `office`: the holder of the [office](#offices) `office`, to whom the receipts are assigned;
    - `household`: a household to which the receipts are assigned, which the city document or the scenario gives.

  Absent, it is paid to the actor that lays it, or, for a due with no kind of actor, to the superior of each holding. An actor that receives a levy, alone or with others, pays it into its [funds](#funds) by their revenues: the funds of a kind share the levy in the shares their `levy` revenues give, so a fund is assigned only a levy that its kind of actor receives. A kind of actor receives a due paid to the superior if the tenure is held of the kind or of any holder, but no fund is assigned such a due by a `levy` revenue: a superior's fund receives it by its `holdings` revenue for the tenure.
- `terms`: the [obligation terms](#obligation-terms) of its rows, in money or goods. Days of labour owed by rule are a [labour obligation](#labour-obligations), not a levy, so no part is in days of labour.
- `dates`: optional. The [date expressions](#date-expressions) on whose days it creates rows, each given once, none counted `from-start`. A range of days creates one row, on its first day, which falls due by the terms' `due`, so a window for payment is a range with a due date at its end.
- `occasion`: optional. The occasion on which it creates rows, in place of dates, an object whose `kind` is one of:
    - `scenario`: the event `event`, an identifier the scenario raises, such as a date the scenario sets or a life event of the ruler's family, a marriage, a knighting or a ransom. The events are the scenario's, not the ruleset's, so the ruleset only names them;
    - `chance`: a yearly `chance`, in thousandths from 1 to 999, drawn on the first day of each year, as an extraordinary tax was granted in some years and not in others;
    - `deficit`: a step of a fund's deficit rule ([M50](mechanisms.md#m50-recourse)) that names the levy.

  A levy on an event creates rows when its event occurs, so it has neither dates nor an occasion, and every other levy has one of the two.
- `surcharges`: optional. The shares added to it, each with `purpose`, an object whose `kind` is `loss`, for loss in carriage or in store; `collection`, for the cost of collecting it; or `fund`, for the [fund](#funds) `fund` of the kind of actor that lays it, which receives the surcharge; and `share`, in thousandths of the levy, from 1 to 1000. No two surcharges are for the same purpose.
- `liable`: optional. Who is liable, giving at least one condition, every condition given holding:
    - `key`: a [key](#statuses) that some status gives, which those liable hold a status giving, at the rate the status gives it;
    - `classes`: [classes](#classes), each given once, of which a liable household is in one;
    - `bands`: [bands](#assessment) of the assessment, each declared in some scale and given once, in one of which a liable holder's total falls;
    - `residence`: `residents`, those resident in the jurisdiction, or `outsiders`, those who are not, such as merchants from elsewhere.

  Absent, everyone its base reaches in the jurisdiction is liable.
- `exemptions`: optional. The exemptions and reduced rates, written as a [labour obligation](#labour-obligations)'s are, with the same rule that no two apply to some of the same persons. An exemption by `household` counts all the household's members, and one by `owed-elsewhere` exempts those who owe the same levy to another actor. A levy on a succession or an estate passing has two more kinds of exemption, which no other levy and no labour obligation has: `kin`, the heirs `heir` of a kinship to the one who died, written as a succession's are ([Levies on events](#levies-on-events)), which are heirs the levy is charged on; and `estate`, estates whose value is `below` a sum in base units of money, at least 1. Two exemptions by `estate` always apply to some of the same estates.
- `bounds`: optional. How far the payee may set the levy's rate each year from the rate the levy gives: `below`, in thousandths of that rate, at most 999, so that the rate is never 0; and `above`, in the same thousandths, at most 1,000,000. The two are not both 0. Absent, the payee may not move the rate.
- `collection`: optional. How it is collected, as [Collection](#collection) describes, which may depend on a switch. Absent, the payer delivers it by its terms.
- `compliance`: optional. The share of the liable base that pays, in thousandths from 1 to 1000. Absent, all of it.
- `remission`: optional. The ways it is remitted, its rows struck out without settlement and added to the total written off ([M7](mechanisms.md#m7-obligation)), each of a different kind, an object whose `kind` is one of:
    - `loss`: by the year's assessed loss ([M15](mechanisms.md#m15-harvest-variation)) when it is `above` a share of the harvest, in thousandths from 1 to 999, with `years`, optional, at least 1, the years for which a remission stands once granted, without inspection. Absent, the loss is judged by inspection each year;
    - `decay`: for an apportioned levy with a `fixed` total, when a community's households fall `below` a share of their number when its total was fixed, in thousandths from 1 to 999;
    - `switch`: while the switch `on` takes one of its values, an object with `switch` and `values` written as a [condition](#conditions)'s are. A levy whose `when` does not hold creates no rows; a levy remitted under a switch creates them and strikes them out, so the sum remitted is reported;
    - `act`: by an [act of remission](#acts-of-remission) ([M51](mechanisms.md#m51-remission)) that remits its arrears or forgives a term of it, resolved against `credit.json` by the final pass.

### Dues

A due is a levy on a holding ([M42](mechanisms.md#m42-levy)). Its `base`, of the kind `due`, has:

- `tenure`: optional. The [tenure](#tenures) on every holding of which it is charged. Absent, it is charged on the single holdings that the city document names, as a rent charge is on one house.
- `amount`: the amount for each term, in the unit of the terms' denomination, an object whose `kind` is one of:
    - `fixed`: a sum or quantity `amount`, at least 1, for the holding;
    - `area`: so much for each hectare: `rates`, at least one, each with `land`, a kind of land; `grade`, optional, a grade of land, absent for land of the kind whose grade has no rate of its own; and `amount`, at least 1. No two rates are for the same kind and grade. A due charged on a tenure needs one of whose objects has an area;
    - `frontage`: `amount`, at least 1, for each metre of a parcel's frontage. A due charged on a tenure needs one of parcels;
    - `stock`: so much for each unit of the capital the superior supplies: `rates`, at least one, each with `good`, a good of the tenure's capital given once, and `amount`, at least 1, for a thousandth of its unit or an item. It needs a tenure whose superior supplies capital;
    - `dwelling`: a rent by dwelling: `rates`, at least one, tried in order, each with `building_type`, optional, the dwelling's [building type](#kinds-of-work), which, with a `share`, is divided into dwellings of the share; `share`, optional, a [dwelling share](#dwelling-shares); `settlement_kinds`, optional, kinds of settlement, each given once; and `amount`, at least 1. A rate applies where each condition it gives holds; only the last gives none, and none applies wherever an earlier one does. Kinds of settlement are resolved against [`settlements.json`](#kinds-of-settlement) by the final pass described under [References between sections](#references-between-sections). A due charged on a tenure needs one of dwellings;
    - `assessment`: a `rate` on the holding's [assessment](#assessment), in thousandths from 1 to 1,000,000. It needs an assessment of holdings, and its terms, and every one of its `land_terms`, are in the assessment's unit;
    - `harvest`: a share of each harvest: `shares`, at least one, each of a `crop` or a `herd` and not both, given once, with `share`, in thousandths from 1 to 1000; and `after`, optional, the dues taken at the field before it, each a due that takes a share of the harvest, given once, as a champart is taken after the tithe. It takes its share of what those dues leave, and of what all those that are taken before them leave in turn, whether it names them or not. A share is of the harvest's output in the good the terms for its land are in, which the crop or herd yields, so a tithe of wool and a tithe of lambs are two dues;
    - `receipts`: a `share` of the holder's net receipts from the holding, in thousandths from 1 to 1000, such as the rents of those who hold of the holder or the tolls of a mill, for a due that passes up a chain. Its terms are in money;
    - `due`: a `rate`, in thousandths from 1 to 1,000,000, on the other due `due` of the holding, which is not the due itself and, if both are charged on tenures, is charged on the same one. The rate is in the other due's unit, so the other due's terms, and each of its terms for a kind of land, have the denomination of this due's terms.

  No due leads back to itself through the dues its amount reads or that are taken before it at the field.
- `advance`: optional. Whether it is paid at the start of each term rather than at its end. False if absent.
- `entry`: optional. The share of a term's amount paid on entry to a holding, in thousandths from 1 to 1000. Absent, none.
- `standing_of`: optional. Whose status, class, household and other standing the levy's `liable` and `exemptions` read: `holder` or `occupier`, the household at the bottom of the chain of holdings. Absent, the holder's. A levy with neither liability nor exemptions does not give `occupier`.
- `new_holdings`: optional. The years, at least 1, for which a new holding, such as reclaimed land, is spared the due. Absent, none.
- `charge`: optional. For a charge created by sale ([M48](mechanisms.md#m48-loan)), such as a rent charge: `years`, the years' purchase at which it is sold, at least 1; `redeemable`, optional, whether the holder may redeem it for the same sum, false if absent; and `lapses`, optional, the years, at least 1, of vacancy or ruin after which it lapses. Absent, it is not one. A charge created by sale is sold under a [kind of loan](#kinds-of-loan) whose `charge` is the due.
- `arrears`: optional. What follows arrears, giving at least one of `penalty`, the share added to arrears, in thousandths from 1 to 1000, and `remedies`, the [rule of default](#rules-of-default) ([M49](mechanisms.md#m49-security-and-default)) whose steps the payee takes against arrears, whose `after` gives the days or terms left unpaid that put the payer in default. The rule calls on no guarantors and keeps no pledge, since a due has no security; takes a person into service only where the due is charged on a tenure that only households hold; and evicts only where the due is the rent of a tenure of dwellings held of a superior. It is resolved against `credit.json` by the final pass. Absent, arrears are carried without penalty or remedy. Forfeiture of the holding for arrears is the tenure's `forfeiture`.
- `land_terms`: optional. [Obligation terms](#obligation-terms), in place of the levy's, for holdings of a kind of land, each with `land`, a kind of land given once on which the amount charges something, and `terms`, which check as the levy's do, as a champart owed in wheat on arable land is owed in wine on a vineyard. Only an amount by area, on the assessment or on the harvest has them.

Whether the payee's side of a due may be sold or bequeathed is not a field of the due: the right to collect it is a holding of an object of the kind `levy` ([M38](mechanisms.md#m38-tenure)), whose tenure gives the rights. Where a due is delivered is the terms' `delivery`, a due taken at the field being delivered at the payer's place; who collects it is the levy's `collection`, and its cost is a surcharge for collection. A due reduced by the year's assessed loss has a remission by `loss`; without one, the holder bears the year.

### Direct levies

A direct levy is a sum owed by each liable payer ([M42](mechanisms.md#m42-levy)). Its `base`, of the kind `direct`, has:

- `payer`: who owes it, an object whose `kind` is one of:
    - `person`: each person, with `age`, optional, bounds on the payer's age in years, written as an exemption's are, and `sex`, optional, `female` or `male`;
    - `household`: each household;
    - `establishment`: each establishment of the [kind of establishment](#kinds-of-establishment) `establishment_kind`;
    - `member`: each member household of a body of the kind of actor `actor_kind`, which has members;
    - `office`: the holder of an office or benefice, of the [offices](#offices) `offices`, optional, each given once, any if absent.
- `rate`: its base and rate, in the unit of its terms' denomination, an object whose `kind` is one of:
    - `sum`: an `amount`, at least 1, for each payer, such as a sum a head;
    - `band`: for a household payer, `sums`, at least one, each with `band`, a [band](#assessment) of some scale given once, and `amount`, at least 1. A household in a band not given owes nothing;
    - `assessment`: for a household payer, a `rate` on its assessment, in thousandths from 1 to 1,000,000, in the assessment's unit;
    - `movables`: for a household payer, a `rate` on the value of its movables, in thousandths from 1 to 1000, in money;
    - `income`: a rate on the payer's year's income, in money, flat or graduated: `steps`, at least one, each with `above`, the income in base units of money above which the step's `rate`, in thousandths from 1 to 1000, applies to the part above it. The first step is from 0 and each is above the one before;
    - `office`: for the holder of an office, a `rate` on the assessed value of the office's income, in thousandths from 1 to 1000, in money;
    - `establishment`: for an establishment, an `amount`, at least 1, with `licensed`, optional, whether the amount is for each unit of the quantity the establishment is licensed for, which the city document gives, false if absent.

  A member of a body is a household for the rates that read a household.
- `chance`: optional. For a levy that falls on payers by chance, such as the fines of a court or a body, the yearly chance for each payer, in thousandths from 1 to 999; the rate is the mean sum. Absent, every payer owes it each term.
- `gives`: optional. What payment gives, an object whose `kind` is `relief`, relief from the [dues](#dues) `levies`, at least one, each given once; or `licence`, for an establishment payer, the licence without which it may not work. Absent, nothing.

### Apportioned levies

An apportioned levy is a total owed by a community and divided among its members by a key ([M42](mechanisms.md#m42-levy)). Its `base`, of the kind `apportioned`, has:

- `community`: the community that owes the total, an object whose `kind` is one of:
    - `body`: each body of the kind of actor `actor_kind`, such as a town, which divides its total among its members by its own `key` and makes good a member's failure by its own `joint` liability ([Rules of a body](#rules-of-a-body));
    - `bodies`: the jurisdiction, whose total is divided among the bodies of the kind of actor `actor_kind` by the `key` given here, each body dividing its quota among its members by its own key, as quotas by ward and then by household are;
    - `households`: the liable households of the jurisdiction, which have no body, among which the payee's officers divide the total by the `key` given here, each household owing its own share, so that arrears fall on households alone.

  A body's key is the only source of the key by which its members share. A key given here is one of a body's keys: `heads`, `households`, `assessment`, `frontage`, `band` or `wealth`, written as a body's are; a key among bodies is not `band`, and a key by assessment or band needs an assessment, or one with bands.
- `total`: how the total is set, an object whose `kind` is one of:
    - `fixed`: a sum or quantity fixed for each community, set in the city document or the scenario, or at a past assessment and unchanged since;
    - `rate`: a `rate`, in thousandths from 1 to 1,000,000, set each year on the community's assessed total, which grows as new land is added, in the assessment's unit;
    - `charge`: what the charge `charge` of the [fund](#funds) `fund` of the kind of actor that lays the levy needs this term: its amount, or the [cost of what it pays for](#funds) if that is less. A charge is in money, so the levy's terms are.
- `assessors`: optional. Who assesses the members' shares: `members`, at no cost, or `officers`, the payee's officers. Absent, the members of a body, and the payee's officers for households without one.

A total is for the year. A levy laid on several dates owes it in equal instalments on them, and a levy granted only some years has a condition or an occasion.

### Levies on events

A levy on an event is charged when an event of another mechanism occurs ([M42](mechanisms.md#m42-levy)), and creates a row at it, falling due by its terms. Its `base`, of the kind `event`, has:

- `event`: the event, an object whose `kind` is one of the events of goods:
    - `passage`: goods passing the `point`, as a toll, an object whose `kind` is `leg`, any leg of the [kind of leg](#kinds-of-leg) `leg_kind`, as a river is tolled along its length; or `work`, a work of the [kind of work](#kinds-of-work) `work` that goods pass, such as a bridge, a gate, a causeway or a quay, which stands neither on a parcel nor at a point;
    - `market-entry`: goods entering a market, of the [forms of market](#forms-of-market) `forms`, optional, each given once, any if absent;
    - `market-sale`: a sale of goods at a market, of the forms `forms`, written as for `market-entry`;
    - `goods-sale`: a sale of goods anywhere in the jurisdiction, of the kinds `sales`, optional, each given once, any if absent: `retail`, to households; `auction`; or `wholesale`, between traders;
    - `crossing`: goods crossing a gateway, as a customs duty, of the [kinds of gateway](#kinds-of-gateway) `gateway_kinds`, optional, each given once, any if absent, with `direction`, optional, `inward` or `outward`, either if absent;
    - `first-sale`: the first sale of a product, as a cloth sealed or a block of metal stamped, of the goods `goods`, at least one, each given once, none a flow good;
    - `facility`: the use of a facility that works the [recipe](#recipes) `recipe` on the user's own goods, paid by the user, as a fee for milling. The recipe is of the custom form, and each recipe of the custom form has a levy on its use, which is its fee;

  or one of the events of persons:
    - `person-sale`: the sale of a person under the [bond](#bonds) `bond`, a bond under which a person is sold: its master may `sell`, a household sells into it, or the outside world buys;
    - `transition`: the [transition](#transitions) `transition`, paid by the person who makes it, as a fee for enfranchisement or admission to the freedom of a town;
    - `marriage`: a marriage of a holder of the [status](#statuses) `status`, paid by the household of the holder who marries, as a serf's merchet;
    - `admission`: admission to a body of the [kind of actor](#kinds-of-actor) `actor_kind`, which has members, paid by the household admitted;
    - `enrolment`: the enrolment of an apprentice under the [term of hire](#terms-of-hire) `hire`, which gives a premium, paid by the apprentice's household;
    - `office`: entry to the [office](#offices) `office`, paid by the holder, as annates; with `confirmation`, optional, false if absent, true where it is charged instead when the overlord confirms an heir in an office filled by `inheritance` with `confirmed`;
    - `default`: days of a [labour obligation](#labour-obligations) not served, paid by the household that owes them, for a levy that labour obligations name as their `fine`;

  or one of the events of holdings, each with `tenures`, optional, the [tenures](#tenures) of the holdings, each given once, any if absent, each one under which the event can occur, and with none given, some declared tenure being one, so that the levy is laid:
    - `sale`: the sale of a holding ([M40](mechanisms.md#m40-transfer-of-a-holding)), under tenures whose holders may sell under some value of the right, as lods et ventes are;
    - `succession`: an heir's succession to a holding ([M41](mechanisms.md#m41-succession)), paid by the heir, as a relief or a heriot is, by the estate's rule or a tenure's regrant to the heir, with `heir`, optional, the heirs it is charged on: `direct`, a child of the body or the spouse of the one who died, or `collateral`, any other heir, such as an adopted heir. Absent, any heir;
    - `tenant`: the entry of a new holder to a holding other than by succession, as a tenant to whom it is let or regranted, paid by the entrant, as an entry fine, under tenures whose holdings are held of someone;
    - `acquisition`: the acquisition of a holding by a corporate actor, which never dies, paid by the actor, under tenures under which some actor may hold, as an amortisation;

  or, of estates:
    - `estate`: an estate passing at a household head's death, paid from it before it is divided, as a death duty;
    - `legacy`: a legacy from the estate's free part to an actor, as a [gift](#gifts-and-offerings) of the free part gives one, paid from it; some gift gives the free part to actors.

  An event names kinds of place, not places: a levy at one market, gate or gateway of a city is the city document's or the scenario's, as a restriction at one place is.
- `rate`: its base and rate, in the unit of its terms' denomination, an object whose `kind` is one of:
    - `sum`: a customary `amount`, at least 1, at any event;
    - `load`: a sum for each load, at goods passing a point, entering a market or crossing a gateway: `rates`, at least one, each with `mode`, a [mode of carriage](#carriage) given once, and `amount`, at least 1, for one unit of the mode, such as a cart or a boat. A mode at a point on a leg uses legs of its kind, and a mode at a crossing of kinds of gateway reaches one of them;
    - `quantity`: a sum for each unit of a good, by weight, piece or volume, at an event of goods: `rates`, at least one, each with `good`, a good given once that is not a flow good, one of the goods first sold at a first sale, and `amount`, at least 1, for each kilogram, litre or item;
    - `value`: a share of the goods' value at the city's price, `rate`, in thousandths from 1 to 1000, in money, at an event of goods;
    - `share`: a share of the goods themselves, `rate`, in thousandths from 1 to 1000, at an event of goods, as a miller's multure. The row is stated at the goods' value at the city's price and settled with the goods, so the terms are in money;
    - `price`: a share of the price, `rate`, in thousandths from 1 to 1000, at a sale, or a share of a holding's value by the [price rule](#the-price-rule) at any other event of holdings. A share of a person's price is in the unit of the bond's price, which the bond gives; a share of the price of goods is in money; a share of a holding's price or value is in money and needs a price rule;
    - `estate`: a share of the value of the estate or the legacy, `rate`, in thousandths from 1 to 1000, in money, at an estate or a legacy passing;
    - `due`: a `rate` on a year of the [due](#dues) `due` of the holding, in thousandths from 1 to 1,000,000, at an event of holdings, as an entry fine of two years' rent is. A due charged on a tenure is a due of holdings of that tenure alone, so the event names that tenure and no other. The rate is in the due's unit, so the levy's terms have the denomination of the due's terms and of each of its terms for a kind of land;
    - `revenue`: a `rate` on the holding's net revenue in the last completed year, in thousandths from 1 to 1,000,000, in money, at an event of holdings, as a year's revenue was the relief of a fief;
    - `best-beast`: one head of the best of the livestock `goods`, at least one, each a good that is livestock, given once, that the one who died held, at a succession or an estate passing, as a heriot. The row is stated at the head's value at the city's price and settled with the head, so the terms are in money; an estate with none of the goods owes nothing.
- `payer`: optional. Which party pays: at a sale, of a person, a holding or goods, `seller`, out of the price, or `buyer`, on top of it, the seller if absent; and at goods passing a point, entering a market or crossing a gateway, `carrier`, the carrier of the goods, their owner if absent. Every other event names its own payer, so no other has a `payer`.
- `schedule`: optional. Rates that differ by good, by direction and by the payer's status, tried in order, each with `goods`, optional, goods each given once, none a flow good, for an event of goods; `direction`, optional, `inward` or `outward`, for a crossing of a gateway either way; `statuses`, optional, [statuses](#statuses) each given once, of which the payer holds one; and `factor`, the rate where the entry applies, in thousandths of the levy's rate, at most 1,000,000, so that 0 exempts and 2000 doubles. An entry applies where each condition it gives holds, and gives at least one. None applies wherever an earlier one does. Where none applies, the levy's rate does.
- `stations`: optional, false if absent. For goods passing a point, whether the toll is taken again at each such point along a route, as at each toll station on a river, rather than once a route.
- `binding`: optional. For the use of a facility, who of the jurisdiction must use it rather than work the recipe themselves or elsewhere, as tenants owed suit of their lord's mill: `users`, at least one, each given once, an object whose `kind` is `household`, every household, or `establishment`, every establishment of the [kind of establishment](#kinds-of-establishment) `establishment_kind`; and `compliance`, optional, the share of them that comply, in thousandths from 1 to 1000, all if absent. Absent, its use is free.
- `compulsion`: optional. For a crossing of a gateway inward or either way, the further share of each cargo that the actor buys by compulsion, as a prise of wine: a [compulsory purchase](#compulsory-purchases-and-sales) made by the kind of actor that lays the levy, from importers at every kind of gateway the crossing is at.
- `grant`: optional. A grant of the levy for a term and a work, as murage or pontage was granted for a town's walls or bridge: `fund`, a [fund](#funds) of the kind of actor that lays the levy, restricted to a term and a work, which receives the levy whole and whose term and work are the grant's. A granted levy has no other payee, no other fund is assigned it, and a revenue of the fund that names it takes all of it.

### Collection

A levy's `collection` gives the ways it is collected, tried in order, each with `settlement_kinds`, optional, the kinds of settlement it is for, each given once, any if absent; and `way`, an object whose `kind` is one of:

- `officers`: by the payee's officers, the holders of the [offices](#offices) whose `collects` names the levy, at a cost in their pay;
- `farm`: by a farmer, who holds the revenue for a term as a holding under the [tenure](#tenures) `tenure`, of the right to collect a levy, let to a bidder for a fixed sum, the `share` of the expected receipts. The tenure is held of any holder or of whoever is paid the levy: the kind of actor that lays it, or, for a due paid to the superior of each holding, a kind of actor its tenure is held of; a superior that may be anyone lets its farm under a tenure held of any holder. The share is in thousandths from 1 to 1000. The farmer keeps what it collects, and meets a shortfall from its own money, or, with `owes`, optional, owes it as a debt secured on the [rule of security](#rules-of-security) `security`, which offers sureties ([M49](mechanisms.md#m49-security-and-default)), and, with `default`, optional, under the [rule of default](#rules-of-default) `default`, which counts days, keeps the pledge only where the rule of security offers one, and keeps it where the rule of security hands a holding over to be redeemed within a term, and absent which the debt is carried and the farmer is never in default, both resolved against `credit.json` by the final pass;
- `community`: by the liable community through the head of its body, of the kind of actor `actor_kind`, which has a head, with the body's joint liability. Only a levy owed by bodies or their members is collected so: one apportioned to bodies of the kind, or a direct levy whose payers are members of a body of the kind;
- `payer`: by the payer, who delivers by the levy's terms.

Only the last way is for any kind of settlement, and none is for kinds of settlement an earlier one covers. Kinds of settlement are resolved against [`settlements.json`](#kinds-of-settlement) by the final pass described under [References between sections](#references-between-sections). The list may depend on a switch, as a lord who farmed out a levy collected it again by his own officers.

A levy's `answers`, optional, says who answers for its arrears, which are carried in the ledger with the remedies of security and default ([M49](mechanisms.md#m49-security-and-default)): `payer`; `body`, the body of a community that owes or collects it, which makes good its members' failures by its joint liability; or `collector`, a farmer that collects it under some value of the switch and `owes` what it does not collect. Absent, the payer.

### Checks

Loading checks each levy, in the order of its fields, and reports the first failure, naming the field:

- Its condition is under a declared switch, as for any condition.
- Its kind of actor is declared, or it is a due charged on every holding of a tenure.
- For a due, its fields, in their order: its tenure is declared and, for a due with no kind of actor, has a superior; its amount checks as [Dues](#dues) describes; its share on entry is from 1 to 1000; it gives `standing_of` as `occupier` only with liability or exemptions; its years for new holdings, years' purchase and years to lapse are each at least 1; its arrears give a penalty from 1 to 1000 or remedies, or both; and its terms by kind of land are for an amount by area, assessment or harvest, each for a declared kind of land given once on which the amount charges something, with terms that check as the levy's do.
- For a direct levy, its fields, in their order: its payer's bounds of age check as an exemption's do, its kind of establishment is declared, its body has members, and its offices are declared and given once; its rate suits its payer, as [Direct levies](#direct-levies) describes, with amounts of at least 1, its bands declared and given once, its rates within their bounds, its steps from 0 and ascending, and its terms in money or in the assessment's unit as the rate needs; its chance is from 1 to 999; and its relief is from dues, each declared and given once, and only an establishment pays for a licence.
- For an apportioned levy, its fields, in their order: its bodies are declared, with keys; its own key suits the community and the assessment; its rate is from 1 to 1,000,000 on an assessment, in the assessment's unit; its fund and charge are declared, and its terms in money; and households without a body are not assessed by their members.
- For a levy on an event, its fields, in their order: its event's kind of leg, forms of market, kinds of gateway, goods, recipe, bond, transition, status, body, term of hire and office are declared, its forms, kinds of sale, kinds of gateway and goods given once, its goods none a flow good, and its recipe of the custom form, as [Levies on events](#levies-on-events) describes, with a bond under which a person is sold, a term of hire with a premium, and a confirmation only in an office filled by inheritance with the heir confirmed; its tenures are declared and given once, those of a sale with holders who may sell, those of a tenant's entry held of someone and those of an acquisition open to actors, and with no tenures, some declared tenure is such a one; its rate suits its event, as [Levies on events](#levies-on-events) describes, with an amount of at least 1, its shares and rates within their bounds, a bond's price and a price rule where a share of a price needs them, a due that is declared, a due of the event's holdings, its livestock declared and given once, its modes declared and given once, each using the leg or reaching a gateway the event is at, its goods declared, given once, none a flow good and, at a first sale, among the goods first sold, and its terms in money or in the unit of the bond's price or of the due and each of its terms for a kind of land as the rate needs; only a sale has a seller or a buyer as its payer, and only goods carried have a carrier; each entry of its schedule gives a condition, its goods only for an event of goods, declared, given once and none a flow good, its direction only for a crossing either way, its statuses declared and given once, its factor at most 1,000,000, and no entry is covered by an earlier one; only goods passing a point are taxed at each station; only the use of a facility has a binding, which binds at least one user, each given once, with its kinds of establishment declared and a share that complies from 1 to 1000; only a crossing inward or either way buys a further share of the cargo, by a declared compulsory purchase made by the kind of actor that lays the levy, from importers at every kind of gateway the crossing is at; and a grant is of a levy with no other payee, to a declared fund of the kind of actor that lays it, restricted to a term and a work.
- A due with no kind of actor has no payee. Its joint payees are at least two, each a declared kind of actor given once, with a share from 1 to 999, the shares coming to 1000; and the office to which receipts are assigned is declared.
- Its terms check as any obligation's do; no part is in days of labour; the kinds of store they deliver to are declared; and the fund at which a claim under them is redeemed is one that some kind of actor declares.
- A levy on an event has neither dates nor an occasion, and any other has one of the two and not both; each date is a date expression that checks, with the crops of its harvest anchors declared, and is not given twice; and a yearly chance is from 1 to 999.
- No two surcharges are for the same purpose; a fund is a fund of the kind of actor that lays the levy, which a due with no kind of actor does not have; and each share is from 1 to 1000.
- Its liability gives at least one condition, and no residence for a due with no kind of actor; its key is given by some status; its classes are declared and given once; and its bands are given once, each a band of some scale of an assessment with bands.
- Each exemption, against those before it, as a labour obligation's are, and its office is declared; an exemption by kinship or by the size of an estate is of a levy on a succession or an estate passing, an estate's sum is at least 1, and an exemption by kinship is of heirs that a levy on a succession is charged on.
- Its bounds are at most 999 below and 1,000,000 above, and not both 0.
- Its collection, under each value of its switch, gives at least one way; the kinds of settlement are given once, only the last way is for any, and none is covered by an earlier one; officers collect a levy that some office collects; a farm is held under a declared tenure of the right to collect a levy, for a share from 1 to 1000; a farm's tenure is held of any holder or of whoever is paid the levy; and a community is collected through a declared kind of actor with a head, the kind of the bodies the levy is apportioned to or whose members pay it, and of no other levy.
- Its compliance is from 1 to 1000.
- Each remission is of a kind no earlier one is; a threshold of loss is from 1 to 999 and its years at least 1; a remission for decay is of an apportioned levy with a fixed total, below a share from 1 to 999; and a remission under a switch names a declared switch and values of it, as for any condition.
- A body answers for arrears only where a body owes or collects the levy, one of which has `joint` liability, by which it answers for its members; and a collector only where a farmer collects it who owes what it does not collect.

After every levy, no due leads back to itself through the dues it reads or is taken after. If dues do so in several loops, the error names a due of one of them, always the same one for the same ruleset.

The levies that the other sections name or need are resolved against this section by the final pass described under [References between sections](#references-between-sections): the fee of each recipe of the custom form in `production.json`, a levy on the use of a facility that works it; those from whose collection points consignments take goods in `markets.json`, each paid to the consignment's kind of actor and owed or paid in its good, under its terms or a due's terms for a kind of land; those by which labour obligations fine days not served, each a levy on the `default` of a labour obligation, and the dues from which a duty of keep relieves the household, each a levy on a holding, in `work.json`, each paid to the obligation's creditor: received by its kind of actor, or assigned to its office or, for a household, to a household, or a due paid to the superior of each holding of a tenure held of any holder, as a household landlord is; those that offices collect, and those assigned to funds, each paid to the fund's kind of actor, not a due paid to the superior of each holding, and not granted to another fund, and a granted levy taken whole by its fund, in `actors.json`; and those that heirs pay to enter under regrant rules, each a levy on a succession to holdings of the regranting tenure, in `holdings.json`, where the same pass checks the rules of tenures that need levies, as [Tenures](#tenures) describes. Each levy laid on the occasion `deficit` is resolved against the [deficit rules](#deficit-rules) of `credit.json` by the same pass: some rule lays it at its `levy` step.

### Compulsory purchases and sales

A compulsory purchase or sale is an exchange that one party cannot refuse, at a price the actor sets ([M43](mechanisms.md#m43-compulsory-purchase-and-sale)): the actor takes goods and pays below the market, late or not at all, or hands goods over and is owed its own valuation. Each has:

- `id`: its identifier, which institutional households' `supply` and levies on a crossing name.
- `when`: optional. A [condition](#conditions) under which it applies, as in a dearth. Absent, always.
- `actor_kind`: the [kind of actor](#kinds-of-actor) that buys or sells, in the jurisdiction of each actor of the kind.
- `direction`: `purchase`, the actor buys and the parties supply; or `sale`, the actor sells and the parties take.
- `good`: the good, neither a flow good nor the money good.
- `parties`: who must supply or take it, an object whose `kind` is one of:
    - `stock`: the owners of a stock of the good within `kilometres`, at least 1, of a kind of `place`, which is not an institutional household, for a purchase, as purveyors took from stocks near the court. The city document places the places;
    - `rural-units`: the rural units of the jurisdiction, each by a quota;
    - `households`: the households whose holders are of the assessment's `bands`, at least one, each given once;
    - `body`: the members of a body of the kind of actor `actor_kind`, which has members and a head, through its head;
    - `producers`: the producers of the good, which some recipe, crop or herd yields, bound to deliver their output by the actor's [monopoly](#monopolies-of-goods) of it, for a purchase;
    - `importers`: the importers at a gateway of the [kinds of gateway](#kinds-of-gateway) `gateway_kinds`, optional, each given once, any if absent, for a share of each cargo, for a purchase;
    - `every-household`: every household, for a set quantity it must buy, for a sale.
- `quantity`: how much each party supplies or takes, an object whose `kind` is one of:
    - `quota`: a yearly `amount` for each party, at least 1, in thousandths of the good's SI unit or in items. A sale and a delivery by the rural units are by quota;
    - `need`: what is needed for rations, for a purchase named by an institutional household's `supply` or, with `during` set to a campaign, by that campaign's ration source;
    - `stock`: what the actor's stock in its stores of the [kind of store](#kinds-of-store) `store_kind` needs to be full;
    - `share`: a `share` of the party's stock, output or cargo, in thousandths from 1 to 1000. Importers give a share of each cargo.
- `price`: the price, read on the day of delivery, an object whose `kind` is one of:
    - `market`: a `share` of the market price, for a good without a posted price, in thousandths, from 1 to 1000 for a purchase and from 1 to 1,000,000 for a sale;
    - `table`: the good's rate in the [rate table](#rate-tables) `table`, which has one;
    - `posted`: the good's [posted price](#price-rules), or a `share` of it, optional, in thousandths from 1 to 1000, all of it if absent. The good's price rule is `posted`;
    - `nothing`: no price, for provisions owed in kind to an institutional household or a campaign, each party feeding `persons` for `days` a year, each at least 1, for a purchase whose quantity is `need`.
- `payment`: optional. How the price is paid, which hospitality does not have: `timing`, optional, `advance`, before delivery, for a purchase; `delivery`, on delivery; or `delay`, a number of `days` after delivery, at least 1, as a sale on credit is paid by a later date, on delivery if absent; `unpaid`, optional, the share never paid, in thousandths from 1 to 1000, for a purchase, none if absent; and `medium`, optional, `money`, or for a purchase `claim`, a claim on the actor created in the ledger, payable `at` a [fund](#funds) `fund` of the kind of actor or at its stores of a kind, `store_kind`, in the `good`, optional, not a flow good, or in money if absent. Absent, the price is paid in full, in money, on delivery. A sale is paid in full and in money, on delivery or later.
- `delivery`: optional. Where the goods are delivered, the kind of `place`, and who bears the `carriage`: `actor` or `party`, the party that supplies or takes them. Absent, they are taken where they lie, and the actor carries them.
- `during`: optional. When it applies: `institution`, while an institutional household of the [kind](#kinds-of-institutional-household) `institution_kind` is present; or `campaign`, during the campaign `campaign` ([M59](mechanisms.md#m59-campaign)). Absent, it stands.
- `commutation`: optional. The `levy` paid in place of it, a direct or an apportioned levy laid by the same kind of actor on dates, which give the yearly or monthly sum.

A kind of `place` is an object whose `kind` is `store`, a store of the kind of store `store_kind`; `market`, a market of the [form](#forms-of-market) `form`; `gateway`, a gateway of the kind of gateway `gateway_kind`; or `institution`, the institutional household whose need a purchase meets. A place names a kind, not a place, and the city document or the scenario places each. Campaigns named by compulsory purchases and sales are resolved against [campaigns](#campaigns) in `settlements.json`.

```json
{
  "compulsions": [
    {
      "id": "purveyance",
      "actor_kind": "crown",
      "direction": "purchase",
      "good": "wheat",
      "parties": { "kind": "stock", "place": { "kind": "market", "form": "market-place" }, "kilometres": 20 },
      "quantity": { "kind": "need" },
      "price": { "kind": "market", "share": 750 },
      "payment": { "timing": { "kind": "delay", "days": 90 }, "unpaid": 200 },
      "delivery": { "place": { "kind": "institution" }, "carriage": "party" },
      "during": { "kind": "institution", "institution_kind": "garrison" },
      "commutation": { "levy": "purveyance-composition" }
    }
  ]
}
```

Loading checks each compulsory purchase or sale after every levy, in the order of its fields, and reports the first failure, naming the field:

- Its condition is under a declared switch, as for any condition; its kind of actor is declared; and its good is declared, neither a flow good nor the money good.
- Its parties: owners of a stock, producers and importers supply a purchase, and every household takes a sale. A stock's place is a store, market or gateway of a declared kind, within at least 1 km; households' bands are at least one, given once, each a band of some scale of an assessment with bands; a body's kind of actor has members and a head; some recipe, crop or herd yields the good of producers, of which the same kind of actor holds a monopoly; and importers' kinds of gateway are declared and given once.
- Its quantity is a quota for a sale and for the rural units, and a share for importers; a quota is at least 1; a need is that of an institutional household whose supply names the purchase or of a campaign that names the purchase as a ration source and is named in its `during`; a stock's kind of store is declared; and a share is from 1 to 1000.
- Its price: a share of the market price is of a good without a posted price, from 1 to 1000 for a purchase and to 1,000,000 for a sale; a rate table is declared and has a rate for the good; a posted price is of a good whose price rule is posted, and its share is from 1 to 1000; and nothing is paid only for a purchase whose quantity is a need, for persons and days of at least 1.
- Its payment is of a price that is paid; a sale is not paid in advance, in part or by a claim; a delay is at least 1 day; the share never paid is from 1 to 1000; and a claim is payable at a fund of the kind of actor or at a declared kind of store, in a good that is not a flow good.
- Its delivery is to a declared kind of place. Delivery to an institutional household requires a purchase with quantity `need` named by a kind of institutional household's `supply`.
- Its institutional household is declared.
- Its commutation is a declared direct or apportioned levy laid by the same kind of actor on dates.

The compulsory purchases that institutional households' `supply` names in `work.json` are resolved against this section by the final pass described under [References between sections](#references-between-sections): each is declared, a purchase, made by the household's keeper, and of a good of its rations.

### Monopolies of goods

A monopoly of a good is an actor's sole right to sell it in its jurisdiction, where it posts the good's price ([M44](mechanisms.md#m44-monopoly-of-a-good)). The good's price rule is [`posted`](#price-rules), so it has no market price there, and the price posted in each territory is the city document's or the scenario's. A charge or a relief by the buyer's band is a levy or a distribution of its own. Each monopoly has:

- `id`: its identifier.
- `actor_kind`: the [kind of actor](#kinds-of-actor) that holds it, in the jurisdiction of each actor of the kind.
- `good`: the good, neither a flow good nor the money good, whose price rule is posted, and which no other monopoly holds.
- `supply`: where the actor's stock comes from, at least one, each given once, an object whose `kind` is one of:
    - `producers`: producers bound to deliver their output at a procurement price, with quotas, by the [compulsory purchase](#compulsory-purchases-and-sales) `compulsion` of the good from its producers by quota, which the actor makes;
    - `establishments`: the actor's own establishments of the [kind](#kinds-of-establishment) `establishment_kind`, at which some recipe that yields the good is worked;
    - `imports`: a `share` of the imports of the good, in thousandths from 1 to 1000.
- `channels`: how the good reaches buyers, at least one, each given once, an object whose `kind` is one of:
    - `shops`: shops the actor runs, establishments of the kind `establishment_kind`, which ration their stock when short as a market does;
    - `merchants`: licensed merchants, who pay the actor for the `quantity` of each licence a year, at least 1, in thousandths of the good's SI unit or in items, in money or, with `claim`, optional, false if absent, with a claim on the actor, collect it at the works and sell it within the jurisdiction;
    - `makers`: licensed makers, who must buy the good from the actor as an input of the [recipe](#recipes) `recipe`, which takes it;
    - `franchise`: the right to make and sell the good in one place, let for a term to a bidder as a holding under the [tenure](#tenures) `tenure`, at the fixed sum the bidder offers. The tenure holds `monopoly` objects, is held of any holder or of the monopoly's kind of actor, is for years or for lives, and is regranted by bid.
- `set_purchase`: optional. The quantity that each party must buy, a compulsory sale of the good by the actor at the posted price, whose quantity and parties it states.
- `leak`: optional. The leak around the monopoly: `restriction`, the [restriction](#restrictions) on selling the good at retail in the jurisdiction of the monopoly's kind of actor that states the share that complies, below 1000, and the factor on the price for the rest; and `source`, where the goods that leak come from, `held-back`, output that bound producers hold back before procurement, or `outside`, the outside world. Absent, everyone complies.

```json
{
  "monopolies": [
    {
      "id": "herring-staple",
      "actor_kind": "crown",
      "good": "herring",
      "supply": [{ "kind": "producers", "compulsion": "herring-delivery" }, { "kind": "imports", "share": 500 }],
      "channels": [{ "kind": "shops", "establishment_kind": "market" }, { "kind": "merchants", "quantity": 1000, "claim": true }],
      "leak": { "restriction": "herring-retail", "source": "held-back" }
    }
  ]
}
```

Loading checks each monopoly after every compulsory purchase and sale, in the order of its fields, and reports the first failure, naming the field:

- Its kind of actor is declared; and its good is declared, neither a flow good nor the money good, not the good of an earlier monopoly, and priced by a posted rule.
- Its supply gives at least one source, each given once: a declared compulsory purchase of the good from its producers by the same kind of actor, by quota; a declared kind of establishment at which some recipe that yields the good is worked; or a share of imports from 1 to 1000.
- Its channels are at least one, each given once: a declared kind of establishment; a licence for a quantity of at least 1; a declared recipe that takes the good; or a declared tenure of `monopoly` objects, held of any holder or of the same kind of actor, for years or for lives, and regranted by bid.
- Its set purchase is a declared compulsory sale of the good by the same kind of actor, at the whole posted price.
- Its leak's restriction is declared, restricts selling the good at retail in the jurisdiction of the same kind of actor, and has a share that complies below 1000; and goods are held back only where bound producers supply the good.

The monopoly of each good whose price rule is posted in `markets.json` is resolved against this section by the final pass described under [References between sections](#references-between-sections): a posted price without one is refused.

### Remittances

A remittance is a standing transfer between two actors, or between an actor and the outside world in either direction, for which nothing is given in return ([M45](mechanisms.md#m45-remittance)): a provincial town's taxes sent on, a capital's income, a tribute. It is not tied to a holding, as a due's share of net receipts is. Each has:

- `id`: its identifier, which funds' revenues and charges and institutional households' `funding` name.
- `when`: optional. A [condition](#conditions) under which it is owed. Absent, always.
- `payer` and `payee`: who pays it and who receives it, each an object whose `kind` is `actor`, each actor of the [kind of actor](#kinds-of-actor) `actor_kind`, or `outside`, the outside world. They are not both the outside world. Both may be of one kind, as for an actor's fund that remits to its own establishment in another place.
- `amount`: how much is owed, in the unit of its terms' denomination, an object whose `kind` is one of:
    - `fixed`: an `amount` fixed for ever, at least 1, owed on each of its dates;
    - `quota`: a quota for each of the payer's levies, `quotas`, at least one, each a `levy` and an `amount` of at least 1;
    - `assessed`: the assessed total of the payer's `levies`, the payer bearing any shortfall in collection;
    - `collected`: what the payer collected of its `levies`, less the share it has `kept`, in thousandths from 1 to 999;
    - `receipts`: a `share` of what the payer's `levies` yield, in thousandths from 1 to 1000;
    - `official`: an `amount` for each unit of the payer's official figure, at least 1. The [assessment](#assessment) gives the payer's kind of actor an official figure;
    - `scenario`: a table of dated quantities that the scenario gives, with `harvest`, optional, false if absent, true if quantities of a good are scaled by the harvest factor at the payer's place ([M15](mechanisms.md#m15-harvest-variation));
    - `call`: an occasional call, with a yearly `chance` in thousandths from 1 to 999, and an `amount`, the size of a call, at least 1. A call for labour from the outside world gives the `institution`, the [kind of institutional household](#kinds-of-institutional-household) as which the gang arrives for the term, fed as its support says; no other call has one. A call for labour owed to the outside world takes the days from the labour budget of the payer's households, and nothing returns.

  The levies of an amount are at least one, each given once, and each paid to the payer's kind of actor, so the payer is not the outside world. The levies of an `assessed`, `collected` or `receipts` amount are owed in the remittance's denomination, and a due among them in that denomination on every kind of land too.
- `stands_for`: optional. What it stands for, and so what ends if it stops, an object whose `kind` is `levies`, the `levies` that the payer now collects for itself, at least one, each given once and paid to the payer's kind of actor; `service`, a duty of service; `standing`, the grant of the [standing](#standings) `standing` ([M52](mechanisms.md#m52-standing)), as the yearly sum for which it was bought; or `tribute`. Absent, nothing.
- `terms`: the [terms](#obligation-terms) on which its rows are stated, settled and delivered. Where goods are owed, the payer's people carry them as a consignment if the delivery says the payer bears the carriage. The terms owe days of labour only for a call, and a call for labour owes nothing besides, neither as a part nor as a medium of settlement.
- `dates`: the days on which it creates rows, at least one, each given once. A table from the scenario and a call have none.
- `arrears`: optional. Its arrears, which are carried: `office`, optional, the [office](#offices) of the payer's kind whose holder answers for them, the payer if absent; and `remedy`, optional, an object whose `kind` is `replace`, the payee replaces the payer's officers; `reduce`, the payee reduces the sum on petition by a `share`, in thousandths from 1 to 999; or `withdraw`, the payee withdraws the levies or the standing that the remittance stands for. Absent, the payer answers, and there is no remedy. The outside world falls into no arrears.

A remittance in money or goods is paid from the [fund](#funds) of the payer's kind whose `charges` name it, which gives the remittance its place among the fund's charges, and is received into the fund of the payee's kind whose `revenues` name it. To the outside world it goes to the outside world's account, and nothing returns. From it, goods arrive at a gateway as the payee's stock and are carried onward as a consignment, and money arrives in the payee's fund. A call for labour moves days of labour ([M33](mechanisms.md#m33-labour-obligation)), not money or goods, so no fund pays or receives it.

```json
{
  "remittances": [
    {
      "id": "fee-farm",
      "payer": { "kind": "actor", "actor_kind": "commune" },
      "payee": { "kind": "actor", "actor_kind": "crown" },
      "amount": { "kind": "fixed", "amount": 72000 },
      "stands_for": { "kind": "levies", "levies": ["tallage"] },
      "terms": { "denomination": { "kind": "money" } },
      "dates": [{ "kind": "mark", "mark": "michaelmas" }],
      "arrears": { "office": "mayor", "remedy": { "kind": "withdraw" } }
    },
    {
      "id": "host-service",
      "payer": { "kind": "actor", "actor_kind": "lordship" },
      "payee": { "kind": "outside" },
      "amount": { "kind": "call", "chance": 100, "amount": 40000 },
      "stands_for": { "kind": "service" },
      "terms": { "denomination": { "kind": "labour", "group": "man" } }
    }
  ]
}
```

Loading checks each remittance after every monopoly, in the order of its fields, and reports the first failure, naming the field:

- Its condition is under a declared switch, as for any condition; its payer's and payee's kinds of actor are declared; and they are not both the outside world.
- Its amount: a fixed or official sum, a quota and a call's size are at least 1; quotas and levies are at least one, each given once, each a declared levy paid to the payer's kind of actor, and the levies of an assessed, collected or receipts amount are owed in the remittance's denomination, on every kind of land for a due; the share kept is from 1 to 999, and a share of receipts from 1 to 1000; an official sum's payer has an official figure; a table scaled by the harvest is of a good; a call's chance is from 1 to 999; and a call for labour from the outside world, and no other, gives a declared kind of institutional household.
- What it stands for: levies are at least one, each given once, each a declared levy paid to the payer's kind of actor.
- Its terms check as any obligation's do; they owe days of labour only for a call, wholly, of a declared labour group; they deliver to declared kinds of store; and a claim under them is redeemed at a fund that some kind of actor declares.
- Its dates: a table from the scenario and a call have none, and any other has at least one, each a date expression that checks, given once.
- Its arrears are of a payer that is not the outside world; their office is an office of the payer's kind; a reduction is by a share from 1 to 999; and only a remittance that stands for levies or standing is withdrawn.
- A remittance in money or goods paid by an actor is paid by a charge of a fund of the payer's kind, and one received by an actor is assigned to a fund of the payee's kind as a revenue.

The remittances that funds receive and whose charges pay them in `actors.json`, and those that fund kinds of institutional household in `work.json`, are resolved against this section by the final pass described under [References between sections](#references-between-sections). A fund's remittance is declared and not owed in days of labour; a revenue's is paid to the fund's kind of actor, and a charge's is paid by it and paid by no other charge of the kind's funds. A remittance that funds a kind of institutional household is paid from the outside world, where the keeper's fund elsewhere is, to the keeper, and is a standing remittance in money or goods: a fund remits no days of labour, and an occasional call does not fund a household's stay.

### Distributions

A distribution is a transfer of a good or of money from an actor to eligible households, at a price that may be nothing, recurring or on an occasion ([M46](mechanisms.md#m46-distribution)): a dole of grain, alms in money, food at a festival. The eligible are the holders of places on a capped list, or all who meet a test, as far as a stock or a budget goes. What is given for holding a post is [pay](#terms-of-hire), not a distribution. Each has:

- `id`: its identifier, which funds' charges and stockholding rules' channels name.
- `actor_kind`: the [kind of actor](#kinds-of-actor) that gives it, in the jurisdiction of each actor of the kind.
- `gives`: what it gives, an object whose `kind` is `good`, the `good`, neither a flow good nor the money good, in the form it is given in, such as grain, bread or cooked food, each a good of its own; `need`, any of the goods of the [need](#needs) `need`; or `money`.
- `quantity`: how much each household or person receives at each collection, at least 1: thousandths of the good's SI unit or items, thousandths of a unit of the need, or base units of money.
- `per`: whom the quantity is for: `household`, each household, or each place on a list, which a household holds; or `person`, each eligible person of the household.
- `child`: optional. For a distribution to each person, what a child receives: a person `below` an age in years, at least 1, receives a `share` of the quantity, in thousandths from 1 to 999. Absent, a child receives as much as anyone.
- `collection`: the days of collection, at least one, each given once. The household's trip to the facility is spread over the days to the next.
- `price`: optional. The price a household pays for a good, as a [price](#prices) is given. Absent, nothing.
- `eligible`: optional. Who is eligible, at least one condition, every condition given holding: `statuses`, the [statuses](#statuses) of eligible persons, each given once; `sex` and `age`, bounds on age in years, for a distribution to each person; `residents`, true if only those resident in the jurisdiction are eligible; `classes`, the [classes](#classes) of eligible households, by rank or by need, each given once; `no_earner`, true if only households with no earner are eligible; and `excluded`, classes whose households are never eligible, each given once and none of `classes`. Absent, every household in the jurisdiction.
- `form`: an object whose `kind` is one of:
    - `list`: a list of at most `cap` places, at least 1, each held by an eligible household. A vacant place is filled by its `vacancy`, `lot`, by lot among eligible applicants, or `household`, by an eligible member of the late holder's household first and otherwise by lot. With `transferable`, optional, false if absent, a place can be sold or left by will;
    - `open`: open to all who are eligible, as far as the stock on hand goes, or for money as far as the fund's charge for it goes;
    - `budget`: a budget of `money` for each collection, at least 1 base unit, with which the actor buys the good ([M17](mechanisms.md#m17-market)) as far as it goes, for a good.
- `open`: optional. When it is open, an object whose `kind` is `marks`, on the [marks](#marks) `marks`, at least one, each given once; `occasion`, on an `occasion` as a [levy's](#levies) is given, other than a fund's deficit; or `switch`, while the [switch](#switches) has the values `on`, as one set by a trigger. Absent, always.
- `facility`: where it is collected: an establishment of the [kind](#kinds-of-establishment) `establishment_kind`, which the actor runs, and `catchment`, optional, the distance in metres, at least 1, within which households collect there. Absent, every eligible household of the jurisdiction collects at its nearest.

A distribution of a good or a need that does not buy it with a budget gives goods from the actor's stock at the facility. Its stock is a fund's, under a [stockholding rule](#stockholding-rules) of a fund of the kind of actor whose `channel` names it. A distribution of money, or one with a budget, is paid from the fund of the kind whose `charges` name it ([Funds](#funds)). Where there is a price, money goes from the household to the actor.

```json
{
  "distributions": [
    {
      "id": "dole",
      "actor_kind": "commune",
      "gives": { "kind": "good", "good": "wheat" },
      "quantity": 2500,
      "per": "person",
      "child": { "below": 12, "share": 500 },
      "collection": [{ "kind": "mark", "mark": "sunday" }],
      "price": { "money": 1, "per": 2 },
      "eligible": { "residents": true, "classes": ["poor", "labourer"] },
      "form": { "kind": "list", "cap": 300, "vacancy": "household" },
      "open": { "kind": "switch", "on": { "switch": "dearth", "values": ["declared"] } },
      "facility": { "establishment_kind": "market", "catchment": 2000 }
    }
  ]
}
```

Loading checks each distribution after every remittance, in the order of its fields, and reports the first failure, naming the field:

- Its kind of actor is declared; its good is declared, neither a flow good nor the money good, and its need is declared; and its quantity is at least 1.
- A child's share is of a distribution to each person, below an age of at least 1, from 1 to 999.
- Its days of collection are at least one, each a date expression that checks, given once.
- Its price is of a good, and checks as any price does.
- Its eligibility gives at least one condition; its statuses and classes are declared and each given once; a sex and an age are of a distribution to each person, and bounds on age check; and its excluded classes are declared, each given once, and none of its classes.
- Its form: a list has at least 1 place, and a budget is of a good, of at least 1 base unit.
- Its opening: marks are at least one, declared and each given once; an occasion is not a fund's deficit, and a chance is from 1 to 999; and a switch's values check.
- Its facility's kind of establishment is declared, and a catchment is at least 1 metre.
- A distribution of money or with a budget is paid for by a charge of a fund of its kind of actor.

The distributions that funds' charges pay for in `actors.json`, and those to which stockholding rules let stock go in `markets.json`, are resolved against this section by the final pass described under [References between sections](#references-between-sections). A charge's distribution is declared, given by the fund's kind of actor, and of money or with a budget, since a charge has nothing to pay for one from stock. A rule's distribution is declared, is given by the kind of actor whose fund owns under the rule, gives goods from stock rather than money or goods bought with a budget, and gives the rule's good or need. Last, once the rules' owners and channels are resolved, each distribution from stock is checked to be named by the channel of some stockholding rule, so that a mistake in a rule is reported in `markets.json` rather than as a distribution without a supply.

### Gifts and offerings

A gift is a transfer from a household to an actor, to other households or to the outside world, for which nothing is owed in return ([M47](mechanisms.md#m47-gift-and-offering)): an offering, alms, a payment for a funeral, an endowment, a benefaction, a feast or a lasting gift. Its occasion is a rung of the giver's [ladder of wants](#ladders-of-wants), the free part of an estate under a [rule of succession](#succession), or an event in the household's life. The section declares kinds of gift, which the other sections name. Each has:

- `id`: its identifier, which ladders' `gift` rungs name.
- `kind`: what is given, an object whose `kind` is one of:
    - `offering`: the `good`, neither a flow good nor the money good, which the giver buys at a market ([M17](mechanisms.md#m17-market)); the share `used` up in the rite, in thousandths from 1 to 1000, goes to the consumption account, and the rest goes to the recipient;
    - `alms`: alms or a collection, in money;
    - `rite`: a payment for the `rite`, `funeral` or `memorial`;
    - `endowment`: money, or with `holding`, optional, false if absent, a holding ([M40](mechanisms.md#m40-transfer-of-a-holding)), that founds or adds to a restricted [fund](#funds) of the recipient during a run, restricted by `restriction` as a fund's `restriction` is given, for the `purpose`, an object whose `kind` is `office`, the pay of an [office](#offices) `office` of the recipient; `institution`, the support of the recipient's [institutional households](#kinds-of-institutional-household) of the kind `institution`, which it keeps; `works`, the building and upkeep of the recipient's works of the [kind of work](#kinds-of-work) `work`; or `mark`, spending on the [mark](#marks) `mark`. An endowment from an estate's free part is a bequest;
    - `benefaction`: the giver pays for something of the recipient's, `pays_for`, an object whose `kind` is `work`, a work of the [kind of work](#kinds-of-work) `work`; `mark`, the recipient's event on the [mark](#marks) `mark`, such as games or a procession; or `measure`, a measure the recipient takes while the [switch](#switches) has the values `on`, as one set by a trigger;
    - `feast`: the `goods`, at least one, each given once, none a flow good nor the money good, are bought, eaten by the guests and given to them; with `status`, optional, the feast confers the [status](#statuses) on the giver;
    - `lasting`: the `good`, neither a flow good nor the money good, which the recipient holds in a fund and never spends.
- `occasion`: optional. When it is given, an object whose `kind` is `mark`, on the [mark](#marks) `mark`; `birth`, `marriage` or `death`, at a birth or a marriage in the household or the death of its head; `office`, when a member of the household takes the [office](#offices) `office`; or `vow`, on a vow, which a household makes at a yearly `rate`, in thousandths from 1 to 999. Absent, through the year, as the giver's ladder of wants spends.
- `classes`: optional. The [classes](#classes) of the households that give it, each given once. Absent, any. A gift at a rung gives none, since the classes whose ladders name it give it.
- `recipient`: to whom it is given, an object whose `kind` is one of:
    - `body`: the actor of the [kind](#kinds-of-actor) `actor_kind` to which the household belongs by religion and residence, which does with it what `into` says;
    - `shares`: kinds of actor, by the `shares` of an estate's free part, at least one, each with an `actor_kind`, given once, a `share`, in thousandths from 1 to 1000, the shares coming to 1000, and `into`, what the kind does with its share;
    - `classes`: the households of the [classes](#classes) `classes`, at least one, each given once, as the guests at a feast;
    - `outside`: the outside world, as a distant shrine is.
- `amount`: how much is given, an object whose `kind` is `rung`, the money that the rung that names the gift gives; `income`, a `share` of the giver's income in the last year, in thousandths from 1 to 1000; or `estate`, the free part of the estate of a head who dies, which the recipient's shares divide.

`into`, what an actor does with a gift, is an object whose `kind` is `fund`, it pays the gift into its [fund](#funds) `fund`, which has a `gifts` revenue; `institution`, it feeds its [institutional households](#kinds-of-institutional-household) of the kind `institution`, which it keeps; or `offices`, it divides the gift among the holders of its `offices`, at least one, each with an [office](#offices) `office` of the kind, given once, and a `share`, in thousandths from 1 to 1000, the shares coming to 1000. An endowment gives no `into`, since it founds or adds to a fund of its own, which is not declared ([Funds](#funds)); every other gift to an actor gives one.

The giver buys an offering's goods and a feast's at a market. A gift moves goods or money from the giver to the recipient's fund, stock or households, a holding moves from the giver or the estate to the fund it founds, and a feast's goods go to the consumption account and to the guests' stocks. A household's spending at a `gift` rung, and the free part of an estate, are how most gifts are made; a fund's `gifts` charge is an actor's spending on gifts of the declared kinds that go to households or the outside world.

```json
{
  "gifts": [
    {
      "id": "alms",
      "kind": { "kind": "alms" },
      "recipient": { "kind": "body", "actor_kind": "church", "into": { "kind": "fund", "fund": "chapter-chest" } },
      "amount": { "kind": "rung" }
    },
    {
      "id": "soul-portion",
      "kind": { "kind": "alms" },
      "occasion": { "kind": "death" },
      "recipient": {
        "kind": "shares",
        "shares": [
          { "actor_kind": "abbey", "share": 600, "into": { "kind": "fund", "fund": "cellarer" } },
          { "actor_kind": "church", "share": 400, "into": { "kind": "offices", "offices": [{ "office": "bishop", "share": 250 }, { "office": "canon", "share": 750 }] } }
        ]
      },
      "amount": { "kind": "estate" }
    },
    {
      "id": "chantry",
      "kind": { "kind": "endowment", "purpose": { "kind": "office", "office": "canon" }, "restriction": { "kind": "fixed" }, "holding": true },
      "occasion": { "kind": "vow", "rate": 5 },
      "classes": ["great"],
      "recipient": { "kind": "body", "actor_kind": "church" },
      "amount": { "kind": "income", "share": 100 }
    }
  ]
}
```

Loading checks each gift after every distribution and the gifts before it, in the order of its fields, and reports the first failure, naming the field:

- What it gives: an offering's good and a lasting gift's are declared, neither a flow good nor the money good, and the share an offering uses is from 1 to 1000; an endowment's mark is declared and its term of restriction is at least 1 year; a benefaction's mark is declared and its switch's values check; and a feast buys at least one good, each declared, given once, neither a flow good nor the money good, and its status is declared.
- Its occasion's mark and office are declared, and a vow's rate is from 1 to 999.
- Its classes are declared and each given once, and a gift at a rung gives none.
- Its recipient: a feast is given to the households of classes, at least one, declared and each given once, and only a feast is; only offerings, alms and payments for rites go to the outside world; a body's kind of actor is declared; only an estate's free part is divided by shares, which are at least one, of declared kinds of actor each given once, from 1 to 1000, and come to 1000; and what each kind does with it is given, except for an endowment, which gives none: a fund of the kind with a `gifts` revenue, a declared kind of institutional household the kind keeps, or offices of the kind, at least one, each given once, by shares from 1 to 1000 that come to 1000. A lasting gift is paid into a fund.
- An endowment's purpose is an office of each kind of actor that receives it, or a kind of institutional household each keeps.
- Its amount: a gift at a rung is not given at death and is named by a rung of some ladder of wants; a share of income is from 1 to 1000; and the free part of an estate is given at death, a household of one of the gift's classes, or of any class for a gift without classes, can come to some rule of succession that leaves a free part, and no earlier gift gives the free part of a household of one of its classes, two gifts without classes overlapping, as do one without classes and any other.

Last, each levy on a `legacy` has a gift that gives the free part of an estate to actors to charge.

The gifts that ladders' `gift` rungs name in `society.json`, the gifts paid into funds and given by their charges in `actors.json`, and the free parts of the rules of succession in `holdings.json`, are resolved against this section by the final pass described under [References between sections](#references-between-sections). A rung's gift is declared and given at a rung, the rung's amount. Some gift is paid into each fund with a `gifts` revenue by the fund's kind of actor, and some gift to households or the outside world is declared for each `gifts` charge to give. Each class whose households can come to a rule of succession that leaves a free part, by the classes and statuses of the rule and of the rules before it, as for a payment at a marriage, gives a gift of the free part, so that the free part of every estate goes somewhere. Different classes may give different gifts, so a classless last rule is met by gifts that between them cover every class that comes to it.

## Credit and deficit

`credit.json` holds the section of credit and deficit:

- `securities`: optional. The [rules of security](#rules-of-security) ([M49](mechanisms.md#m49-security-and-default)).
- `defaults`: optional. The [rules of default](#rules-of-default) ([M49](mechanisms.md#m49-security-and-default)).
- `loans`: optional. The [kinds of loan](#kinds-of-loan) ([M48](mechanisms.md#m48-loan)).
- `recourse`: optional. The [recourse lists](#recourse) of households ([M50](mechanisms.md#m50-recourse)).
- `deficits`: optional. The [deficit rules](#deficit-rules) of funds ([M50](mechanisms.md#m50-recourse)).
- `acts`: optional. The [acts of remission](#acts-of-remission) ([M51](mechanisms.md#m51-remission)).

Loading checks the section after the section of levies and transfers: rules of security, which name the crops of `production.json`, the tenures of `holdings.json`, the bonds and statuses of `society.json`, the goods of `goods.json`, the levies of `levies.json` and the bodies of `actors.json`; then rules of default, which name the tenures of `holdings.json` and the bonds of `society.json`; then kinds of loan, which name the rules of security and default, the classes and ladders of wants of `society.json`, the kinds of actor and funds of `actors.json`, the occupations, labour groups and labour obligations of `work.json`, the stockholding rules, kinds of store and consignments of `markets.json`, the bands of the assessment of `holdings.json`, the levies and dues of `levies.json`, the crops of `production.json`, the marks of the calendar, the switches of `time.json`, and the rate tables of `money.json` and the goods of `goods.json` in their terms; then recourse lists, which name the kinds of loan, the classes and bonds of `society.json`, the stockholding rules of `markets.json`, the terms of hire of `work.json` and the tenures of `holdings.json`; then deficit rules, which name the kinds of loan and rules of default, the kinds of actor and funds of `actors.json`, the rate tables of `money.json`, the levies of `levies.json` and the statuses of `society.json`; then acts of remission, which name the kinds of loan, recourse lists and rules of default, the kinds of actor of `actors.json`, the switches of `time.json`, the statuses, bonds and transitions of `society.json` and the levies of `levies.json`. A kind of loan may have a condition, and the parts, settlement and delivery of its terms may depend on a switch, as any obligation's do; no other field of a kind of loan does. The code is in `crates/tenure-core/src/ruleset/credit.rs`.

```json
{
  "securities": [
    {
      "id": "peasant-pledge",
      "offers": [
        { "kind": "crop", "crop": "wheat", "share": 500 },
        { "kind": "possession", "tenant": true, "redeem": 3, "share": 600 },
        { "kind": "labour", "bond": "debt-service", "exempt": ["noble"] },
        { "kind": "sureties", "count": 2 }
      ]
    },
    {
      "id": "tithing",
      "offers": [{ "kind": "guarantee", "actor_kind": "village", "group": true }]
    }
  ],
  "defaults": [
    {
      "id": "foreclosure",
      "after": { "kind": "days", "days": 30 },
      "steps": [{ "kind": "penalty", "share": 50 }, { "kind": "guarantors" }, { "kind": "keep", "excess": true }, { "kind": "service", "bond": "debt-service" }]
    },
    { "id": "distraint", "after": { "kind": "terms", "terms": 2 }, "steps": [{ "kind": "penalty", "share": 100 }, { "kind": "seizure" }] },
    { "id": "no-remedy", "after": { "kind": "terms", "terms": 1 }, "steps": [{ "kind": "nothing" }] }
  ],
  "loans": [
    {
      "id": "seed-corn",
      "lender": { "kind": "households", "classes": ["great"] },
      "borrower": { "kind": "recourse", "classes": ["smallholder", "labourer"] },
      "reach": "settlement",
      "terms": { "denomination": { "kind": "good", "good": "wheat" }, "due": { "kind": "anchor", "anchor": { "harvest-end": "wheat" } } },
      "cap": { "kind": "bands", "sums": [{ "band": "lesser", "amount": 500000 }] },
      "security": "peasant-pledge",
      "default": "foreclosure",
      "charge": { "kind": "term", "share": 333 },
      "overdue": { "share": 50, "dates": [{ "kind": "mark", "mark": "michaelmas" }] },
      "relief": { "crop": "wheat", "below": 500 },
      "class": "subsistence",
      "refusal": 3
    },
    {
      "id": "shop-credit",
      "lender": { "kind": "seller" },
      "borrower": { "kind": "buyer", "down": 500, "goods": ["wine"] },
      "terms": { "denomination": { "kind": "money" }, "due": { "kind": "mark", "mark": "michaelmas" } }
    },
    {
      "id": "rente",
      "lender": { "kind": "households", "classes": ["great"] },
      "borrower": { "kind": "deficit", "actor_kind": "bakers-guild" },
      "terms": { "denomination": { "kind": "money" }, "due": { "kind": "never" } },
      "charge": { "kind": "periodic", "share": 83, "dates": [{ "kind": "mark", "mark": "michaelmas" }] },
      "redeemable": true,
      "default": "no-remedy"
    },
    {
      "id": "house-rent",
      "lender": { "kind": "fund", "actor_kind": "church", "fund": "chapter-chest" },
      "borrower": { "kind": "recourse", "classes": ["artisan"] },
      "terms": { "denomination": { "kind": "money" }, "due": { "kind": "never" } },
      "charge": { "kind": "due", "due": "rent-charge" }
    },
    {
      "id": "harvest-advance",
      "lender": { "kind": "households", "classes": ["great"] },
      "borrower": { "kind": "recourse", "classes": ["labourer"] },
      "terms": { "denomination": { "kind": "money" }, "due": { "kind": "anchor", "anchor": { "harvest-end": "wheat" } } },
      "security": "tithing",
      "repayment": { "kind": "labour", "group": "man", "rate": { "kind": "day-rate", "wage_factor": 800 } }
    },
    {
      "id": "town-notes",
      "lender": { "kind": "compelled", "take": { "kind": "balance", "share": 100 } },
      "borrower": { "kind": "deficit", "actor_kind": "commune" },
      "terms": { "denomination": { "kind": "money" }, "due": { "kind": "on-presentation" }, "transferable": true, "redeemed": { "fund": "chamber" } },
      "limit": { "yearly": 250, "outstanding": 1000 },
      "class": "public"
    }
  ],
  "recourse": [
    {
      "id": "smallholders",
      "classes": ["smallholder"],
      "steps": [
        { "kind": "reserve", "threshold": { "kind": "food", "days": 60 } },
        { "kind": "stock" },
        { "kind": "rungs" },
        { "kind": "pledge", "loans": ["seed-corn"] },
        { "kind": "hire", "term": "servant-by-year" },
        { "kind": "holding", "part": true },
        { "kind": "arrears", "order": ["loans", "levies", "dues"] },
        { "kind": "leave", "struck_out": 10, "threshold": { "kind": "arrears", "terms": 2 } }
      ]
    },
    {
      "id": "labourers",
      "classes": ["labourer"],
      "steps": [
        { "kind": "pledge", "loans": ["harvest-advance", "seed-corn"] },
        { "kind": "bind", "bonds": ["slavery"] },
        { "kind": "dwelling" },
        { "kind": "arrears", "order": ["dues"] },
        { "kind": "leave" }
      ]
    },
    {
      "id": "artisans",
      "classes": ["artisan"],
      "steps": [{ "kind": "borrow", "loans": ["house-rent"] }, { "kind": "arrears", "order": ["levies", "loans"] }, { "kind": "leave" }]
    }
  ],
  "deficits": [
    {
      "id": "town-recourse",
      "actor_kind": "commune",
      "steps": [
        { "kind": "reserve" },
        { "kind": "transfer", "fund": "granary" },
        { "kind": "charges" },
        { "kind": "press", "default": "distraint" },
        { "kind": "borrow", "loans": ["town-notes"] },
        { "kind": "status", "status": "burgess", "yearly": 4 },
        { "kind": "remit" }
      ]
    },
    { "id": "guild-recourse", "actor_kind": "bakers-guild", "steps": [{ "kind": "short" }, { "kind": "borrow", "loans": ["rente"] }] },
    { "id": "lord-recourse", "actor_kind": "lord", "steps": [{ "kind": "rates", "tables": ["lords-rates"] }, { "kind": "holdings" }] }
  ],
  "acts": [
    {
      "id": "jubilee",
      "actor_kind": "crown",
      "prompts": [{ "kind": "accession" }, { "kind": "switch", "on": { "switch": "dearth", "values": ["declared"] } }],
      "interval": 10,
      "loans": { "classes": ["subsistence"] },
      "holdings": { "keep": 500 }
    }
  ]
}
```

### Rules of security

A rule of security says what stands behind an obligation ([M49](mechanisms.md#m49-security-and-default)): the securities a debtor offers, in order, the first it has being taken. A [kind of loan](#kinds-of-loan) names the rule its borrower offers, and a farmer who owes a shortfall names the rule its debt is secured on ([Collection](#collection)). A security's value is reckoned when it is offered, and the most lent on it is a share of that value. A rule of security has:

- `id`;
- `offers`: the securities, at least one, in the order in which a debtor offers them, each an object whose `kind` is one of:
    - `crop`: the coming crop of a holding, of the declared [crop](#crops) `crop`;
    - `charge`: a holding charged with the debt but left with the debtor;
    - `possession`: a holding handed to the creditor, who has its use and yield in place of the loan's charge and bears its levies, until the debtor redeems it for the same sum. `tenant`, optional, false if absent, is whether the debtor stays on and works it as the creditor's tenant; `redeem`, optional, the years, at least 1, within which the debtor may redeem it, at any time if absent. A tenure whose upkeep or levies a `creditor` bears ([Tenures](#tenures)) makes this creditor bear them while it is in possession;
    - `pawn`: goods placed in the lender's store for `days`, at least 1: `goods`, optional, the goods pawned, each given once, none a flow good, and any good that is not a flow good if absent;
    - `labour`: a member of the debtor's household, or the debtor, who enters the [bond](#bonds) `bond` by its `pledge` entry and serves the creditor in place of the loan's charge, the members being those the entry names. `exempt`, optional, the [statuses](#statuses) whose holders may not be pledged, each given once, none if absent;
    - `bonded`: a person the debtor holds under one of the bonds `bonds`, at least one, each given once, each of whose masters may `pledge`;
    - `claim`: a claim the debtor holds on another ([M7](mechanisms.md#m7-obligation));
    - `stored`: stock the debtor owns in another's store ([M20](mechanisms.md#m20-store)), as a warehouse receipt;
    - `income`: the receipts of the [levy](#levies) `levy`, which the debtor receives, assigned to the creditor if the debtor defaults. A kind of loan's `income` repayment is the way the loan is repaid; this is a security that the creditor draws on only on default;
    - `guarantee`: the guarantee of the debtor's [body](#rules-of-a-body), of the kind of actor `actor_kind`, whose members pay for a debtor who defaults, sharing the payment by the body's `key`, which it has. With `group`, optional, false if absent, the debtor's smaller group within the body guarantees rather than the whole body, for a body with `groups`;
    - `sureties`: the guarantee of `count` named households, at least 1, the debtor's sureties.

  Each of `crop`, `charge`, `possession`, `pawn`, `labour`, `bonded`, `claim` and `stored` has `share`, optional, the most lent on it, in thousandths of its value from 1 to 1000, and its whole value if absent. A holding's value is that of [the price rule](#the-price-rule), a crop's the expected harvest at its price, and a person's the price under the bond, so a `labour` offer is under a bond with a `price`, as a bond whose masters may `pledge` already is. No offer is taken wherever an earlier one would be: one of the same kind for the same crop, levy or body and group, for the same bond with no status exempt that the later does not exempt, or, for a pawn or a person held under bonds, for every good or bond the later is for. A holding is offered only where its tenure lets the holder `pledge` it under the switch's value at the time, and so a rule offers one only where some tenure's holdings may be pledged under some value.

A kind of loan with a `cap` and a rule of security is capped by the lower of the two.

### Rules of default

A rule of default says what a creditor may do when an obligation is not met ([M49](mechanisms.md#m49-security-and-default)): when the debtor is in default, and the steps the creditor then takes, in order, each as far as those before it leave the debt unpaid. A [kind of loan](#kinds-of-loan) names the rule its lender follows, a farmer who owes a shortfall names the rule its payee follows ([Collection](#collection)), and a [due](#dues) names the rule its payee follows against arrears as its `remedies`. A rule of default has:

- `id`;
- `after`: when a debtor is in default, an object whose `kind` is `days`, with `days`, at least 1, after the day what is owed falls due unpaid; or `terms`, with `terms`, at least 1, the obligation's terms left unpaid: a due's terms, or the dates of a loan's periodic charge.
- `steps`: at least one, each kind given once, in order, each an object whose `kind` is one of:
    - `penalty`: a `share` of what is owed added to it, in thousandths from 1 to 1000;
    - `guarantors`: payment by the guarantors or sureties of the loan's [security](#rules-of-security), who then hold the claim on the debtor;
    - `seizure`: seizure of the debtor's goods, and with `holdings`, optional, false if absent, of its holdings whose [tenure](#tenures) lets a creditor seize them under the switch's value at the time, at a valuation, the debt reduced by it. `valuation`, optional, is the share of their worth at which they are taken, in thousandths from 1 to 1000, and their whole worth if absent. A rule seizes holdings only where some tenure's may be seized under some value;
    - `keep`: the creditor keeps what was pledged, and the debt is struck out; with `excess`, optional, false if absent, the creditor returns what the pledge is worth beyond the debt;
    - `service`: a member of the debtor's household, or the debtor, enters the [bond](#bonds) `bond` by its `default` entry and serves the creditor, the members being those the entry names. The bond's `term` says for how many years they serve, after which the debt is void, or whether they serve until it is repaid;
    - `eviction`: eviction from a dwelling whose rent is owed;
    - `nothing`: the debtor cannot be compelled, and the creditor does nothing. It is the rule's only step.

A holding handed to the creditor and not redeemed within its term ([Rules of security](#rules-of-security)) puts the loan in default on the day the term ends, and the rule's `keep` step gives the holding to the creditor. Forfeiture of a holding to its superior for its dues in arrears is not a step: it is the tenure's `forfeiture`, which counts the terms of its dues left unpaid apart from any rule of default.

### Kinds of loan

A kind of loan is money or a good handed over now against a return later ([M48](mechanisms.md#m48-loan)): a loan of seed grain repaid at the threshing floor, an actor's loan from its fund, a price left owing on a sale, a perpetual rent sold for a capital sum, a loan an actor forces on households or takes from them. A loan is rows of the ledger, one for the principal and one for each charge as it falls due. A kind of loan is lent in one denomination, so a rate that differs by what is lent, as grain lent at a third and silver at a fifth, is a kind of loan for each. A kind of loan has:

- `id`;
- `when`: optional. A [condition](#conditions), under which loans of the kind are made.
- `lender`: who lends, an object whose `kind` is one of:
    - `households`: the households of the [classes](#classes) `classes`, at least one, each given once, each with a [ladder of wants](#ladders-of-wants), its own or a grade's, that lends its `surplus` or has an `asset` rung for a `loan` made, or, for a kind that sells a due, for a `rent-charge`;
    - `fund`: the actors of the [kind](#kinds-of-actor) `actor_kind`, from the money of their [fund](#funds) `fund`, whose surplus rule has a `lend` step, or a `buy` step for a kind that sells a due, so the loan is in money;
    - `stock`: the actors of the kind `actor_kind`, from the stock of their fund `fund`, which a [stockholding rule](#stockholding-rules) owned by the fund lets go in loans of this kind;
    - `seller`: the seller of goods, for the price left owing, to a `buyer`;
    - `dealer`: dealers or agents of the [occupation](#occupations) `occupation`, against goods to come;
    - `compelled`: the households of the borrowing actor's jurisdiction, compelled to lend it money, to a `deficit` borrower, which takes them at a step of its deficit rule. `take` is what the actor takes from each household, an object whose `kind` is `bands`, with `sums`, at least one, each with `band`, a [band](#assessment) of some scale given once, and `amount`, at least 1, in base units of money, a household in a band not given lending nothing; or `balance`, a `share` of the household's money, in thousandths from 1 to 1000.
- `borrower`: who borrows, and on what occasion, an object whose `kind` is one of:
    - `recourse`: the households of the [classes](#classes) `classes`, at least one, each given once, at the `borrow` step of their [recourse list](#recourse) for an unsecured kind or the `pledge` step for a secured one ([M50](mechanisms.md#m50-recourse)), which names the kind;
    - `buyer`: a buyer, for the share of a price not paid down, from a `seller`: `down`, optional, 0 if absent, the share paid down in thousandths, at most 999; and `goods`, optional, the goods sold so, each given once, none a flow good, and any good if absent. The principal is the price left owing, so the loan is in money;
    - `deficit`: the actors of the [kind](#kinds-of-actor) `actor_kind`, under the [deficit rule](#deficit-rules) of one of their funds ([M50](mechanisms.md#m50-recourse)), which names the kind at its `borrow` step;
    - `compelled`: the households of the lending actor's jurisdiction, assigned loans by band, which they must take and repay with the charge, from a `fund` or a `stock`. `sums` are the sums assigned, written as a `bands` take's are, in the loan's denomination, a household in a band not given being assigned nothing.

  An actor that borrows by force has a `compelled` lender and a `deficit` borrower, so the fund charges that service its debt name it as they name any loan the actor borrows.
- `reach`: optional. How near the lender and the borrower must be: `settlement`, in the same settlement; `rural-unit`, in the same rural unit; `tenancy`, tied as landlord and tenant, the lender the landlord; or `clientage`, tied as dealer and client, for a `dealer`. Absent, anywhere.
- `terms`: the [terms](#obligation-terms) of the principal. The denomination is what is lent, money or a good, since it is handed over; a `stock` lends a good, and a `fund` and `compelled` households money. `due` gives when the loan falls due, as a date expression, such as the end of a crop's harvest, a date or a mark; as `never`, for a loan whose charge is paid each period for ever; or as `on-presentation`, for a note. A loan whose `term` gives when it falls due has no `due` in its terms, and a loan has one or the other, since a loan with neither would fall due the day it is made. A note is a claim on the actor that borrows, which passes from hand to hand: its terms are `redeemed` at a [fund](#funds) of the `deficit` borrower's kind of actor, which pays what is presented as far as it holds the money or the good.
- `term`: optional. When the loan falls due, where its terms do not say, an object whose `kind` is one of:
    - `levy`: on the next of the dates of the [levy](#levies) `levy`, which is laid on dates;
    - `shipment`: on the arrival of a shipment of the [consignment](#consignments) `consignment`, and `lost`, what becomes of the loan if the cargo is lost: `void`, it is struck out; or `owed`, it falls due on the day the cargo is lost;
    - `life`: on the death of the lender, which is neither an actor nor `compelled` households.
- `cap`: optional. The most lent to one borrower, an object whose `kind` is `bands`, with `sums`, at least one, each with `band`, a [band](#assessment) of some scale given once, and `amount`, at least 1, in the loan's denomination, a household in a band not given borrowing nothing, for households that borrow at their `recourse`; or `income`, a `share` of the borrower's income in the last year, in thousandths from 1 to 1,000,000, for a loan in money. Absent, a borrower may borrow as much as the lender has to lend. Households compelled to borrow are assigned their sums, so such a kind has no cap.
- `security`: optional. The [rule of security](#rules-of-security) that the borrower offers, whose shares of a security's value cap the loan beside its `cap`. An actor that borrows by force or by notes gives none, nor does the seller of a due, whose holding the due is charged on, nor do households compelled to borrow, which are assigned their sums. Only households offer a member's `labour` or their body's `guarantee`, and a rule that offers an `income` is for a `deficit` borrower, a fund of whose kind of actor receives the levy, which is not the levy out of which the loan is repaid. Absent, the loan is unsecured.
- `default`: optional. The [rule of default](#rules-of-default) under which the lender acts when the borrower does not pay. A rule that counts terms is for a loan with a `periodic` charge, whose dates are its terms; one that calls on `guarantors` is for a loan whose security offers a `guarantee` or `sureties`, and one that keeps the pledge for a loan whose security offers something else; one that takes a person into `service` is for households that borrow; and none evicts, since a loan is not rent. A loan whose security hands a holding over to be redeemed within a term has a rule that keeps the pledge, so that a holding not redeemed in time is the creditor's. Absent, the loan is carried with its charges, and the borrower is never in default.
- `limit`: given exactly for a kind under which an actor lends or borrows by force or issues notes. The most the actor lends or borrows under the kind, in thousandths of its yearly revenue, from 1 to 1,000,000: `yearly`, what it borrows in a year, given exactly where it borrows, by a `compelled` lender or by notes; and `outstanding`, what it owes or is owed under the kind at once. What an actor lends by force is otherwise bounded by its fund, so such a kind has no `yearly`.
- `charge`: optional. The charge while the loan runs, an object whose `kind` is one of:
    - `term`: a `share` of the principal for the term, whatever its length, due with the principal;
    - `periodic`: a `share` of the principal outstanding due on each of its `dates`, at least one, each a [date expression](#date-expressions) given once;
    - `due`: the [due](#dues) `due`, a charge created by sale, sold on the borrower's holding to the lender, such as a rent charge. The lender pays the due's amount times its years' purchase as the principal, and receives the due each term. The due has a `charge`, is charged on single holdings rather than on a tenure, is owed in the loan's denomination, and is paid to the lender: to a household for `households`, and for a `fund` to the kind of actor that lays it, with no other payee, the fund receiving it as a revenue. The holder sells it, so the borrower is `recourse` households or a `deficit` actor, and the lender is `households` or a `fund`. The due is owed for ever, so the loan is never due, and the due's `charge` says whether the holder may redeem it and when it lapses.

  Each share is in thousandths, from 1 to 1,000,000. Absent, the loan carries no charge until it is overdue. A loan that is never due has a periodic charge or a due.
- `overdue`: optional. The charge once the loan is overdue: a `share` of what is overdue, in thousandths from 1 to 1,000,000, due on each of its `dates`, written as a periodic charge's are, until it is paid. A loan that is never due is never overdue, so it has none.
- `redeemable`: optional, false if absent. Whether the borrower may repay a loan that is never due, for the same sum, and so end its charge, as the seller of a rente may. Only a loan that is never due and does not sell a due has it.
- `repayment`: optional. How the loan is repaid, where not by its terms, an object whose `kind` is one of:
    - `labour`: in days of the [labour group](#labour-groups) `group`, served in the season the labour obligation gives, for households that borrow. `rate`, a [day rate](#conversions), gives what a day served repays in the loan's denomination. The days are owed under the [labour obligations](#labour-obligations) that arise from the kind, of which there is at least one;
    - `income`: out of the receipts of the [levy](#levies) `levy`, assigned to the lender, who receives them first until the loan is repaid, for a `deficit` borrower, a fund of whose kind of actor receives the levy, which is owed in the loan's denomination.

  Absent, the loan is repaid by its terms: in its denomination, or in another good at a rate, at the payer's or the payee's choice, as their `settlement` gives.
- `relief`: optional. For households that borrow, and a loan that falls due by a date in its terms rather than by a `term`: where the assessed harvest ([M15](mechanisms.md#m15-harvest-variation)) of the borrower's land falls below a share of a normal harvest, the loan stands over to the next harvest, with no charge for the year. `crop` is the declared [crop](#crops) whose harvest is assessed and to whose next harvest the loan stands over; `below` is the share, in thousandths from 1 to 999.
- `class`: optional. The class of the kind for remission ([M51](mechanisms.md#m51-remission)): `subsistence`, `trade` or `public`. Absent, it has none, and no act of remission reaches it by class.
- `refusal`: optional, for a kind with a `default`. The years, at least 1, for which a lender refuses a borrower who has defaulted under it. A loan without remedy, which the lender cannot enforce, has a rule of default whose only step is `nothing` and a refusal. Absent, none.

A sale on credit at a market ([M17](mechanisms.md#m17-market)) is a loan from a `seller` to a `buyer`, and its terms of credit are the kind of loan's: the share paid down, the goods sold so, the due date and the charges. The price of a [compulsory sale](#compulsory-purchases-and-sales) paid after a delay is not a kind of loan: the taker does not choose to borrow and the price carries no charge, so the delay alone gives the day the price falls due.

### Recourse

A recourse list is what the households of classes do, in order, when they are short of food or money ([M50](mechanisms.md#m50-recourse)). Each step is defined by another mechanism. The design gives every household two steps: it lets its obligations fall into arrears, and then it leaves. A list puts steps before those two, and a class with no list takes only them. A step yields money when its own mechanism pays, and what is offered at one step is not offered again at another. A recourse list has:

- `id`;
- `classes`: the [classes](#classes) whose households follow it, at least one, each given once. A class follows at most one list.
- `steps`: the steps, in order, each kind given once, ending with `arrears` and then `leave`. Each is an object whose `kind` is one of:
    - `reserve`: draw on the reserve kept under the class's [stockholding rules](#stockholding-rules);
    - `stock`: sell the stock that the class's stockholding rules sell at `recourse`, in the order of the rules;
    - `rungs`: give up rungs of the [ladder of wants](#ladders-of-wants), from the top;
    - `borrow`: borrow without security, under the [kinds of loan](#kinds-of-loan) `loans`, at least one, each given once, in order;
    - `pledge`: borrow on security, under the kinds of loan `loans`, in order, offering each one's security in the order of its [rule of security](#rules-of-security);
    - `hire`: send a member into service under the [term of hire](#terms-of-hire) `term`, whose advance the household takes;
    - `holding`: sell a holding ([M40](mechanisms.md#m40-transfer-of-a-holding)), or with `part`, optional, false if absent, a part of one;
    - `bind`: sell a member, or the household's head, into one of the [bonds](#bonds) `bonds`, at least one, each given once, in order, by the bond's `sale` entry, the price going to the household;
    - `dwelling`: move to a lesser dwelling;
    - `arrears`: let obligations fall into arrears, those of the kinds `order`, at least one, each given once, first, in order: `dues` to the superior of a holding, other `levies`, the charges and principal of `loans`, and the days owed under `labour` obligations. Obligations of a kind not given are left unpaid last;
    - `leave`: leave the settlement ([M62](mechanisms.md#m62-movement-of-persons-and-households)). With `struck_out`, optional, the years, at least 1, after which the debts the household left behind are struck out, the creditor keeping any pledge. Absent, they are carried.

  Each step has `threshold`, optional, which says when the household takes it: `food`, when it has fewer than `days` days of food in store, or `arrears`, when an obligation is past due for `terms` of its terms. Absent, the household takes the step when the steps before it leave it short.

A step's kind is how a [trigger](#triggers) names it when it counts the households at a step of recourse.

### Deficit rules

A deficit rule is what a [fund](#funds) does, in order, when it cannot meet its charges ([M50](mechanisms.md#m50-recourse)). It is a list of the same form as a household's recourse, and each step is defined by another mechanism. A fund names the rule it follows as its `deficit`. A step yields money when its own mechanism pays, and money a fund receives can be spent from the next day. A deficit rule has:

- `id`;
- `actor_kind`: the [kind of actor](#kinds-of-actor) whose funds follow it, at least one of them.
- `steps`: the steps, at least one, in order, each kind given once. Each is an object whose `kind` is one of:
    - `reserve`: draw on the fund's reserve;
    - `transfer`: borrow from the fund `fund` of the same actor, not one that follows the rule;
    - `charges`: cut charges, from the end of the fund's list;
    - `places`: lower the places of the [institutional households](#kinds-of-institutional-household) it keeps;
    - `upkeep`: leave yearly upkeep unpaid, so that the work decays. A fund that keeps declared kinds of work must keep at least one kind with yearly upkeep or have an upkeep charge to follow a rule with this step;
    - `stock`: sell stock early, under the [stockholding rules](#stockholding-rules) owned by the fund that sell at `recourse`, under one of which each fund that follows the rule owns stock;
    - `short`: pay offices and members short;
    - `purchases`: leave [compulsory purchases](#compulsory-purchases-and-sales) unpaid;
    - `press`: press those in arrears to the fund under the [rule of default](#rules-of-default) `default`;
    - `officers`: call on officers for their obligatory spending;
    - `rates`: raise the rates of the [rate tables](#rate-tables) `tables`, at least one, each given once, within their `bounds`;
    - `levy`: lay the [levies](#levies) `levies`, at least one, each given once, in order, each laid by the kind of actor on the occasion `deficit` with no `payee`, so that it is paid to the actor;
    - `borrow`: borrow, take a forced loan or issue notes, under the [kinds of loan](#kinds-of-loan) `loans`, at least one, each given once, in order, each with a `deficit` borrower;
    - `status`: sell the [status](#statuses) `status`, up to `yearly`, at least 1, in a year;
    - `holdings`: sell rights or holdings;
    - `arrears`: fall into arrears to its overlord;
    - `draw`: draw on its overlord or the outside world, which is recorded;
    - `remit`: remit what it cannot collect, writing off its own arrears. It names no [act of remission](#acts-of-remission), which an actor proclaims on its own prompts and which strikes out what others are owed as well.

A trigger's `recourse` condition counts households, not funds, so it names no step of a deficit rule: a fund's steps are its actor's decisions, which the actor or the player takes.

### Acts of remission

An act of remission is an act of an actor that strikes out stated kinds of obligation in its jurisdiction and may undo what default has already done ([M51](mechanisms.md#m51-remission)). Each act is an event, journalled as a change of switch is, and in Scenario mode a command. Its rows are struck out of the ledger with no money moving. An act has:

- `id`;
- `actor_kind`: the [kind of actor](#kinds-of-actor) that proclaims it, in the jurisdiction of each actor of the kind.
- `prompts`: what prompts it, at least one, each kind given once. Each is an object whose `kind` is one of:
    - `accession`: a new ruler of the actor, in the first year of the reign;
    - `switch`: a [switch](#switches) taking one of some values, with `on`, a `switch` and its `values`, written and checked as a [condition](#conditions) is. A switch set by a trigger whose `recourse` condition counts households at the `bind` step, or with a member in `service` for a debt, prompts an act when the share of such households passes a threshold;
    - `scenario`: an `event` that the scenario raises, such as a date it gives;
    - `command`: a command, in Builder mode or by the player in Scenario mode.
- `interval`: optional. The least number of years between two acts, at least 1. Absent, none.
- `settlement_kinds`: optional. The [kinds of settlement](#kinds-of-settlement) whose places in the jurisdiction it covers, each given once. Absent, the whole jurisdiction.
- `statuses`: optional. The [statuses](#statuses) of the debtors it covers, each given once. Absent, every debtor.
- What it does, at least one of:
    - `loans`: the loans it voids, at least one of `kinds`, [kinds of loan](#kinds-of-loan), and `classes`, their classes for remission (`subsistence`, `trade` or `public`), each given once. A kind named is not of a class named, and some kind of loan is of each class named.
    - `arrears`: the [levies](#levies) laid by its kind of actor whose arrears it remits, each given once.
    - `term`: the [dues](#dues) laid by its kind of actor of which it forgives one term, each given once.
    - `release`: the [bonds](#bonds) from which the persons who entered them for a debt, by pledge, default or sale, go free, each given once. Each is left by a [transition](#transitions) prompted by the act that every person under the bond takes, which gives the status they go to. The households that stand jointly for a bond so released are released with them. Persons who entered the bond otherwise, such as by purchase, stay under it.
    - `holdings`: the return of holdings forfeited or sold in distress since the last act to their former holders or their heirs, with `keep`, optional, the sum the holder may pay the former holder to keep the holding, in thousandths of its value, from 1 to 1000. Absent, every such holding returns. A holding forfeited or sold at the `holding` step of recourse, seized by a rule of default, or kept by a creditor to whom it was pledged, carries the name of its former holder, and in a rural unit the area and the row it left, until the next act. The record follows the holding through later sales, successions and divisions; a holding sold in distress more than once since the last act returns to the earliest former holder recorded.

Each levy an act remits or of which it forgives a term has `act` among its [remissions](#levies), and each levy with an `act` remission is named by some act. The kinds of settlement an act covers are resolved against [`settlements.json`](#kinds-of-settlement) by the final pass described under [References between sections](#references-between-sections).

### Checks

Loading checks each rule of security before the kinds of loan, in the order of its fields, and reports the first failure, naming the field:

- Its offers are at least one, and none is taken wherever an earlier one would be.
- Each offer: a crop is declared; a holding is offered, charged or handed over, only where some tenure's holdings may be pledged under some value, and is redeemed within at least a year; a pawn's goods are declared, given once and none a flow good, and its days at least 1; a member's labour is under a declared bond entered by pledge, which has a price, and its exempt statuses are declared and given once; a person held under bonds names at least one, each declared, given once and one whose masters may pledge; a levy is declared; a guarantee is by a body with a key, and with smaller groups where a group guarantees; sureties are at least 1; and a share is from 1 to 1000.

Loading checks each rule of default after the rules of security, in the order of its fields, and reports the first failure, naming the field:

- Its delay is at least 1 day or 1 term.
- Its steps are at least one, each kind given once, and `nothing` is the only step where it is given.
- Each step: a penalty is from 1 to 1000; a seizure of holdings is only where some tenure's holdings may be seized under some value, and its valuation is from 1 to 1000; and a service is under a declared bond entered by `default`.

Loading checks each kind of loan, in the order of its fields, and reports the first failure, naming the field:

- Its condition is under a declared switch, as for any condition.
- Its lender: a kind that sells a due is lent by households or a fund; the classes of households are at least one, declared, given once, and each has a ladder that lends, or for a kind that sells a due a ladder that lends or has a rung for a rent charge; a fund's kind of actor and fund are declared, and the fund's surplus rule has a `lend` step, or a `buy` step for a kind that sells a due; a stock's kind of actor and fund are declared, and some stockholding rule owned by the fund lets stock go in loans of the kind, under some value of its channel; a seller lends to a buyer; a dealer's occupation is declared; and compelled households lend to a `deficit` borrower, by bands checked as a cap's are or by a share of their money from 1 to 1000.
- Its borrower: the classes of households are at least one, declared and given once; a buyer borrows from a seller, pays down at most 999, and its goods are declared, given once and none a flow good, and the loan is in money; an actor's kind is declared and has a fund with a deficit rule; and compelled households borrow from a fund or a stock, by bands checked as a cap's are.
- Only a dealer lends to clients.
- Its terms check as any obligation's do; the denomination is money or a good, a good for a stock and money for a fund and for compelled households that lend; the kinds of store they deliver to are declared; the loan has a due date or a term, not both; and a note is borrowed by a `deficit` actor and redeemed at a fund that its kind of actor declares.
- Its term: a levy is declared and laid on dates; a consignment is declared; and the lender on whose death a loan falls due is not a fund, a stock or compelled households.
- Its cap: there is none for compelled households that borrow; bands are for households that borrow at their recourse, at least one, each a band of some scale of an assessment with bands, given once, with an amount of at least 1; and a share of income is from 1 to 1,000,000, for a loan in money.
- Its security: the rule of security is declared; the borrower is not an actor that borrows by force or by notes, nor households compelled to borrow, and the kind does not sell a due; a rule that offers a member's labour or a body's guarantee is for households that borrow; and each levy whose receipts the rule offers is received by a fund of a `deficit` borrower's kind of actor and is not the levy out of which the loan is repaid.
- Its default: the rule of default is declared; a rule that counts terms is for a loan with a periodic charge; a rule that calls on guarantors is for a loan whose security offers a guarantee or sureties, and one that keeps the pledge for a loan whose security offers something other than a guarantee or sureties; a rule that takes a person into service is for households that borrow; no rule evicts; and a loan whose security hands a holding over to be redeemed within a term has a rule that keeps the pledge.
- Its limit: it is given exactly for a kind under which an actor lends or borrows by force or issues notes; `yearly` is given exactly where the actor borrows; and each bound is from 1 to 1,000,000.
- Its charge: a loan that is never due has a periodic charge or a due; a charge for the term is not on a loan that is never due; a share is from 1 to 1,000,000; a periodic charge's dates are at least one, each a date expression that checks, with the crops of its harvest anchors declared, and not given twice; and a due is sold on a loan that is never due, by `recourse` households or a `deficit` actor, and is a declared due that is a charge created by sale, charged on single holdings, owed in the loan's denomination and paid to the lender, a fund receiving it as a revenue.
- Its charge once overdue: the loan is not one that is never due, and its share and dates check as a periodic charge's do.
- Its redemption: only a loan that is never due and does not sell a due is redeemable.
- Its repayment: days of labour are served by households that borrow, of a declared labour group, at a day rate that converts them into the loan's denomination, and some labour obligation arises from the kind; and an income is for a `deficit` borrower, from a declared levy that a fund of its kind of actor receives, owed in the loan's denomination.
- Its relief: it is for households that borrow, on a loan that falls due by a date in its terms, with a declared crop and a share from 1 to 999.
- Its refusal is for a kind with a rule of default, and is at least 1 year.

Loading checks each recourse list after the kinds of loan, in the order of its fields, and reports the first failure, naming the field:

- Its classes are at least one, declared and given once.
- Its steps end with `arrears` and then `leave`, and each kind is given once.
- Each step: a threshold is at least 1 day or 1 term; `reserve` is for classes that each own a stockholding rule that keeps a reserve, and `stock` for classes that each own one that sells at `recourse`; the kinds of loan of `borrow` and `pledge` are at least one, each given once, declared and borrowed at `recourse` by every class of the list, unsecured at `borrow` and secured at `pledge`; a term of hire is declared and pays an advance to the worker or the worker's parents; a holding is sold only where some tenure that households may hold, any household or the members of a body, lets its holders sell under some value, and a part only where that tenure also lets them divide; the bonds of `bind` are at least one, each given once, declared and entered by `sale`; the kinds of obligation of `arrears` are at least one, each given once; and the years after which a debt left behind is struck out are at least 1.

After a list's fields, it checks that none of the list's classes follows an earlier list.

Loading checks each deficit rule after the recourse lists, in the order of its fields, and reports the first failure, naming the field:

- Its kind of actor is declared.
- Its steps are at least one, each kind given once.
- Each step: a fund lent from is one of the kind of actor's; a rule of default is declared; the rate tables of `rates` are at least one, each given once, declared, posted by the kind of actor and with an entry that has bounds; the levies of `levy` are at least one, each given once, declared, laid by the kind of actor, paid to it with no `payee` and laid on the occasion `deficit`; the kinds of loan of `borrow` are at least one, each given once, declared and borrowed by the kind of actor under a deficit rule; and a status is declared, with a yearly number of at least 1.

Loading checks each act of remission after the deficit rules, in the order of its fields, and reports the first failure, naming the field:

- Its kind of actor is declared.
- Its prompts are at least one, each kind given once, and a switch's condition is checked as any condition is.
- Its interval is at least 1.
- Its kinds of settlement are each given once.
- Its statuses are each given once and declared.
- It voids a loan, remits arrears, forgives a term, releases a bond or returns holdings.
- Its loans: at least one kind or class; the kinds each given once, declared and none of a class named; the classes each given once, each the class of some kind of loan.
- Its arrears and its term: each levy given once, declared, laid by the act's kind of actor and remitted by an `act`, and a levy whose term it forgives a due.
- Its release: each bond given once, declared and entered by pledge, default or sale, and left by a transition out of its status, prompted by the act, with no condition on a switch, no conditions and no share refused.
- Its holdings: a sum to keep one from 1 to 1000, and some recourse list with a `holding` step, some rule of default that seizes holdings, or some kind of loan secured on a holding, charged or handed over, whose rule of default has a `keep` step.

After the last act, it checks that each class of a kind of loan borrowed at `recourse` follows a list that names the kind at its `borrow` or `pledge` step, and that a kind of loan with a `deficit` borrower is named at the `borrow` step of a deficit rule of the borrower's kind of actor.

The kinds of loan, rules of security, default and deficit, acts of remission and steps of recourse that the other sections name or need are resolved against this section by the final pass described under [References between sections](#references-between-sections): the steps of recourse at which triggers count households in `time.json`, each a kind of step that some recourse list has, or `arrears` or `leave`, which every household takes, or `service`, which some rule of default has; the lenders that buy claims in `money.json`, for which some kind of loan is declared, and each rate table with an entry that has `bounds`, whose poster's kind of actor has a deficit rule that raises it; each stockholding rule of a class that sells at `recourse` in `markets.json`, whose class follows a list with a `stock` step, each such rule of a fund, whose fund follows a deficit rule with a `stock` step, and the kinds of loan to which stockholding rules let stock go, each declared, lent by the rule's owner, the fund that owns under the rule from its stock or the households of the class that does, and a loan of the rule's good, since only households and funds lend from stock; in `society.json` each class whose ladder lends, whose households lend under some kind of loan, each bond entered by `pledge`, a member's labour under which some rule of security offers, each bond whose masters may `pledge`, a person held under which some rule offers, each bond entered by `sale`, which some recourse list names at its `bind` step, each bond entered by `default`, under which some rule of default takes a person into service, and each transition prompted by `default`, whose `loan`, or some kind of loan if it names none, is borrowed by households, at their recourse or by force, under a rule of default, and each transition prompted by an act of remission, whose act is declared and releases a bond on the status the transition leaves; the kinds of loan that labour obligations arise from in `work.json`, each declared, borrowed by households, at their `recourse` or by force, who owe the days, repaid in days of labour, and lent by the obligation's creditor: a `household` creditor for households or a dealer that lend, and an `actor` of the lender's kind for a fund or a stock, and each such obligation owes days, not keep, of the labour group in which the loan is repaid; in `actors.json` the deficit rule each fund follows, which is declared, for the fund's kind of actor and has no `transfer` step from the fund itself, the kinds of loan on which a fund receives charges, each lent by the fund's kind of actor from a fund or its stock, those on which a charge services debt, each borrowed by the fund's kind of actor, neither a kind that sells a due, which is received and paid as a levy, and each fund whose surplus rule has a `lend` step, from which some kind of loan that does not sell a due is lent; in this section each deficit rule, which some fund follows, each fund that follows a rule with a `stock` step owning stock under a stockholding rule that sells at `recourse`; in `holdings.json` each tenure whose upkeep or levies a `creditor` bears, for which some rule of security hands a holding to the creditor, and each tenure whose holdings may be seized under some value of `seizable`, for which some rule of default seizes holdings; and in `levies.json` each levy laid on the occasion `deficit`, which some deficit rule lays, each levy remitted by an `act`, whose arrears some act of remission remits or a term of which it forgives, each due that is a charge created by sale, which some kind of loan sells, each due's `remedies`, a declared rule of default that calls on no guarantors and keeps no pledge, since a due has no security, takes a person into service only for a due charged on a tenure that only households hold, since its payer may otherwise be an actor, and evicts only for a due charged on every holding of a tenure of dwellings held of a superior, which is rent, and each farmer's debt, whose rule of security is declared, offers sureties, and offers no member's labour, income or guarantee, which are checked against a kind of loan's borrower, and whose rule of default, if it names one, is declared, counts days rather than terms, since the debt is one sum, neither takes a person into service nor evicts, since a farmer may be an actor and owes no rent, keeps the pledge only where the rule of security offers one other than sureties, and keeps it where the rule of security hands a holding over to be redeemed within a term.

## Settlements and works

`settlements.json` holds the section of settlements and works:

- `materials`: optional. The [materials](#materials) of roofs and walls ([M55](mechanisms.md#m55-work)).
- `works`: optional. The [kinds of work](#kinds-of-work) ([M55](mechanisms.md#m55-work)), building types among them.
- `street_ranks`: optional. The [street ranks](#street-ranks), highest first.
- `standings`: optional. The [standings](#standings) that places hold ([M52](mechanisms.md#m52-standing)).
- `settlement_kinds`: optional. The [kinds of settlement](#kinds-of-settlement), each a set of standings.
- `building_rules`: optional. The [building rules](#building-rules) of jurisdictions and standings ([M54](mechanisms.md#m54-building-rule)).
- `foundations`: optional. The [foundation templates](#foundations) by which actors found places ([M53](mechanisms.md#m53-foundation)).
- `private_building`: optional. The [private building rule](#private-building) by which holders build without commands ([M65](mechanisms.md#m65-private-building)). Absent, no one does.
- `water`: optional. The [kinds of water and the rules of water networks](#water-networks) ([M56](mechanisms.md#m56-water-network)). Absent, no kind of water is declared.
- `fields`: optional. The [ground fields](#ground-fields) ([M57](mechanisms.md#m57-ground-field)). Absent, none are declared.
- `hazards`: optional. The [kinds of hazard](#hazards) ([M58](mechanisms.md#m58-hazard)). Absent, none are declared.
- `campaigns`: optional. The [campaigns](#campaigns) that actors call ([M59](mechanisms.md#m59-campaign)). Absent, none are declared.

Loading checks the section after the section of credit and deficit: materials, then kinds of work, which name the materials, the marks and switches of `time.json`, the money good of `money.json`, the goods of `goods.json`, the kinds of store and kinds of leg of `markets.json`, the dwelling shares of `society.json`, the occupations, terms of hire, kinds of establishment, labour obligations and kinds of institutional household of `work.json`, the kinds of actor and funds of `actors.json`, and the levies, compulsory purchases, remittances and gifts of `levies.json`; then standings, which name the switches of `time.json`, the kinds of actor and funds of `actors.json`, the levies and remittances of `levies.json` and the kinds of work; then kinds of settlement, which name the standings; and then building rules, which name the switches of `time.json`, the goods of `goods.json`, the statuses of `society.json`, the kinds of actor of `actors.json`, the levies of `levies.json`, and the standings, street ranks, materials and kinds of work; and then foundation templates, which name the switches of `time.json`, the conversions of land of `production.json`, the statuses of `society.json`, the occupations and kinds of institutional household of `work.json`, the kinds of actor, offices and funds of `actors.json`, the grants of `holdings.json`, and the standings and kinds of work; and then the private building rule, which names the classes of `society.json`, the kinds of actor and funds of `actors.json`, the kinds of loan of `credit.json` and the dues of `levies.json`, and the kinds of work; and then the water networks' rules, which name the goods of `goods.json`, the kinds of leg of `markets.json`, the occupations of `work.json` and the levies of `levies.json`. Loading then checks the effects on kinds of water, followed by the ground fields, hazards and campaigns. Campaigns name the marks of the calendar, goods, kinds of actor, labour obligations, labour groups, terms of hire, kinds of institutional household, occupations, bonds, statuses, transitions, compulsory purchases, remittances and grants. No field of the section depends on a switch, and only a building rule and a foundation template have a condition. The code is in `crates/tenure-core/src/ruleset/settlements.rs`.

```json
{
  "materials": [
    { "id": "thatch", "parts": ["roof"] },
    { "id": "tile", "parts": ["roof"] },
    { "id": "wattle-and-daub", "parts": ["wall"] },
    { "id": "timber", "parts": ["roof", "wall"] }
  ],
  "works": [
    {
      "id": "house",
      "form": {
        "kind": "building",
        "storeys": { "least": 1, "most": 4 },
        "roof": { "allowed": ["tile", "thatch"], "default": "tile" },
        "wall": { "allowed": ["timber", "wattle-and-daub"], "default": "timber" },
        "shares": ["house", "floor", "room"],
        "establishments": ["bakery", "tavern", "workshop"],
        "stores": [{ "store": "cellar" }],
        "ruin": { "years": [{ "material": "timber", "years": 15 }, { "material": "wattle-and-daub", "years": 8 }], "rebuild": 600 }
      },
      "cost": {
        "unit": "each",
        "goods": [{ "good": "timber", "quantity": 8000000 }, { "good": "straw", "quantity": 1500000, "material": "thatch" }],
        "labour": [{ "occupation": "carpenter", "days": 40000 }, { "occupation": "labourer", "days": 30000 }],
        "per_season": 2,
        "season": "building-season"
      },
      "upkeep": { "kind": "share", "share": 20 },
      "condition": { "fall": 100, "restore": { "kind": "share", "share": 300 }, "scaled": 600, "failed": 200 },
      "keeper": { "kind": "holder" },
      "labour_sources": [{ "kind": "hire" }],
      "goods_sources": [{ "kind": "stock" }, { "kind": "purchase" }],
      "started_by": ["command", "planned", "private"]
    },
    {
      "id": "baths",
      "form": {
        "kind": "building",
        "storeys": { "least": 1, "most": 1 },
        "roof": { "allowed": ["tile"], "default": "tile" },
        "wall": { "allowed": ["timber"], "default": "timber" },
        "flows": [{ "good": "bath", "capacity": 200000 }],
        "ruin": { "years": [{ "material": "timber", "years": 20 }], "rebuild": 500 }
      },
      "cost": { "unit": "each", "labour": [{ "occupation": "carpenter", "days": 150000 }], "per_season": 1 },
      "upkeep": { "kind": "share", "share": 30 },
      "condition": { "fall": 100, "restore": { "kind": "share", "share": 300 }, "scaled": 600, "failed": 200 },
      "keeper": { "kind": "fund", "actor_kind": "town", "fund": "chamber" },
      "labour_sources": [{ "kind": "contract", "establishment_kind": "carpenters-shop" }],
      "started_by": ["command", "planned"]
    },
    {
      "id": "town-wall",
      "form": { "kind": "fortification" },
      "cost": {
        "unit": "metre",
        "goods": [{ "good": "stone", "quantity": 4000000 }, { "good": "lime", "quantity": 300000 }],
        "labour": [{ "occupation": "mason", "days": 3000 }, { "occupation": "labourer", "days": 6000 }],
        "per_season": 150,
        "season": "building-season"
      },
      "upkeep": { "kind": "share", "share": 10 },
      "condition": { "fall": 50, "restore": { "kind": "share", "share": 300 }, "scaled": 700, "failed": 300 },
      "keeper": { "kind": "fund", "actor_kind": "town", "fund": "murage" },
      "labour_sources": [
        { "kind": "owed" },
        { "kind": "hire" },
        { "kind": "hungry", "when": { "switch": "dearth", "values": ["famine"] } }
      ],
      "goods_sources": [{ "kind": "purchase" }, { "kind": "compulsion", "compulsion": "stone-carriage" }],
      "started_by": ["command", "planned"],
      "effects": [{ "kind": "enclosure" }]
    },
    {
      "id": "bridge",
      "form": { "kind": "segment" },
      "cost": { "unit": "metre", "labour": [{ "occupation": "mason", "days": 20000 }], "per_season": 20 },
      "upkeep": { "kind": "fixed", "labour": [{ "occupation": "mason", "days": 500 }] },
      "condition": { "fall": 100, "restore": { "kind": "share", "share": 400 }, "scaled": 600, "failed": 250 },
      "keeper": { "kind": "toll", "levy": "pontage" },
      "labour_sources": [{ "kind": "hire" }],
      "started_by": ["command"],
      "effects": [{ "kind": "route", "leg_kind": "road", "capacity": 200, "closes": true }]
    },
    {
      "id": "well",
      "form": { "kind": "water" },
      "cost": { "unit": "each", "labour": [{ "occupation": "labourer", "days": 30000 }], "per_season": 2 },
      "upkeep": { "kind": "fixed", "labour": [{ "occupation": "labourer", "days": 1000 }] },
      "condition": { "fall": 100, "restore": { "kind": "share", "share": 300 }, "scaled": 500, "failed": 100 },
      "keeper": { "kind": "levy", "levy": "well-rate" },
      "labour_sources": [{ "kind": "hire" }],
      "started_by": ["command"],
      "effects": [{ "kind": "source", "source": "well" }]
    }
  ],
  "street_ranks": [{ "id": "high-street" }, { "id": "street" }, { "id": "lane" }],
  "standings": [
    {
      "id": "borough",
      "held": ["chartered"],
      "scope": "settlement",
      "suburbs": true,
      "grantor": "crown",
      "confirmed": true,
      "grantee": { "kind": "actor", "actor_kind": "town" },
      "gained": [{ "kind": "petition", "price": { "kind": "yearly", "remittance": "fee-farm" } }],
      "requires": { "households": 200, "offices": true },
      "lost": [{ "kind": "revoked" }, { "kind": "arrears", "terms": 3 }],
      "player": ["seek"]
    },
    {
      "id": "market",
      "held": ["granted"],
      "scope": "settlement",
      "radius": 10000,
      "grantor": "crown",
      "grantee": { "kind": "actor", "actor_kind": "lord" },
      "gained": [
        {
          "kind": "petition",
          "price": { "kind": "lump", "money": 12000, "from": { "kind": "fund", "fund": "purse" }, "fund": "treasury" }
        }
      ],
      "lost": [{ "kind": "market", "years": 3 }],
      "player": ["seek", "give"]
    }
  ],
  "settlement_kinds": [
    { "id": "town", "standings": ["borough"] },
    { "id": "market-town", "standings": ["market"] },
    { "id": "village" }
  ],
  "building_rules": [
    {
      "id": "borough-ordinance",
      "over": { "kind": "standing", "standing": "borough" },
      "limits": {
        "heights": [{ "rank": "lane", "storeys": 2 }],
        "roof": ["tile", "slate"],
        "distances": [{ "work": "cesspit", "decimetres": 20 }],
        "equipment": [{ "by": "household", "good": "bucket", "quantity": 1 }]
      },
      "changes": [{ "change": "over-street", "levy": "court-fines" }],
      "encroachment": { "streets": [{ "rank": "street", "decade": 2, "floor": 30, "fee": 12 }] },
      "after_hazard": { "kind": "replan", "firebreaks": 60, "compensation": true },
      "compliance": 700
    }
  ],
  "foundations": [
    {
      "id": "new-town",
      "founder": "lord",
      "founds": "settlement",
      "agent": { "kind": "headship", "office": "mayor", "share": 333 },
      "land": [{ "kind": "in-hand" }, { "kind": "bought" }],
      "layout": {
        "grid": 200,
        "lots": { "unit": "house", "area": 400 },
        "reserved": ["market-place", "church"]
      },
      "package": { "standings": ["borough"], "exemption": 10, "build_within": 1 },
      "outlay": { "works": [{ "work": "town-wall", "count": 1 }] },
      "settlers": [{ "kind": "offer" }, { "kind": "trades", "occupations": ["smith", "weaver"] }]
    }
  ],
  "private_building": {
    "months": 6,
    "payback": 12,
    "households": ["merchant"],
    "loans": ["rente"],
    "sites": ["divide-building", "vacant", "back", "storey", "outside"],
    "surplus": { "share": 100, "months": 24, "responses": [{ "response": "decay", "share": 500 }] },
    "establishments": { "distance": 400 }
  },
  "water": {
    "kinds": [
      { "id": "well", "role": { "kind": "source", "drinkable": true, "well": true } },
      { "id": "spring", "role": { "kind": "source", "drinkable": true } },
      { "id": "river", "role": { "kind": "source" } },
      { "id": "aqueduct", "role": { "kind": "channel", "loss": 100 } },
      { "id": "canal", "role": { "kind": "channel", "navigation": { "leg_kind": "river", "flow": 50000 } } },
      { "id": "fountain", "role": { "kind": "outlet", "serves": { "kind": "facility", "good": "well-water" }, "class": "public" } },
      { "id": "irrigation", "role": { "kind": "outlet", "serves": { "kind": "land" }, "class": "grant" } },
      { "id": "pond", "role": { "kind": "body" } }
    ],
    "allotment": { "kind": "priority", "classes": ["public", "grant"] },
    "turns": true,
    "grants": { "lapses": ["death", "sale"] },
    "cut": ["command", "scenario"]
  }
}
```

### Materials

A material is what a roof or a wall may be built of, such as thatch, tile, timber or stone. Building types allow materials for each part, and each building has its own within what its type allows. The fire and contamination [fields](#ground-fields), the build cost and the years to ruin read a building's materials. A material has:

- `id`;
- `parts`: the parts of a building it may be used for, at least one, each given once: `roof` or `wall`.

### Kinds of work

A kind of work is a built thing with a cost to build, optional yearly upkeep, a condition and an effect ([M55](mechanisms.md#m55-work)). A building type is a kind of work that stands on a parcel, from a cottage to a temple, and open ground, such as a market place or a cemetery, is another kind that stands on a parcel. The other kinds stand along a line or at a point: a wall, a tower, a gate, a bridge, a well or a fountain. A ruleset declares separate kinds only where the simulation treats the works differently, in what they house, hold or cost. A difference of look alone, such as a region's manner of building, belongs to the tileset, and a difference of material belongs to the building, within what its type allows. A building known by name, such as a city's palace or gaol, is a building of a general type with its name in the gazetteer. The identifiers of the kinds of work that a tileset draws are listed for France and Rome in [building-types.md](../rulesets/building-types.md). A kind of work has:

- `id`;
- `form`: where works of the kind stand, an object whose `kind` is one of:
    - `building`: a building type, a building on a parcel, with the fields below;
    - `ground`: open ground on a parcel, with no building, such as a market place or a cemetery, with `establishments`, optional, the [kinds of establishment](#kinds-of-establishment) it may house, each given once, and none if absent;
    - `segment`: a property of a street segment, such as a bridge, paving or a sewer;
    - `leg`: a property of a route leg ([M22](mechanisms.md#m22-route-leg)), such as a causeway or a towpath;
    - `fortification`: a fortification, such as a town wall, a tower or a gate;
    - `water`: a water feature, such as a well, a fountain, an aqueduct or a harbour;
    - `point`: a work at a point, such as a cesspit.
- the fields of its [costs and keepers](#costs-and-keepers), which every kind has, whatever its form;
- `effects`: optional. Its [effects](#effects).

A building or open ground is a [structure](layers.md#structures) of the city document, and a fortification a [fortification](layers.md#fortifications). A work at a point, such as a cesspit, is an entry in its [parcel's](layers.md#city-blocks-and-parcels) `points`. A work on a [street segment](layers.md#street-nodes-and-street-segments), [route leg](upper-layers.md#route-legs) or [water feature](layers.md#water) is an entry in that feature's `works` list. A structure's kind and materials, the shares of the dwellings and the kinds of the establishments in it, a fortification's kind and the kinds of point and attached works are checked against this section when a city is validated against the ruleset ([validation.md](validation.md#ruleset-keys)).

A building type has:

- `storeys`: its storeys, an object with `least`, at least 1, and `most`, at least the least.
- `roof`: the materials its roof may be of, an object with `allowed`, at least one, each given once, each a [material](#materials) for a `roof`; and `default`, one of them, the material of a building whose own the city document does not give.
- `wall`: the materials its walls may be of, as `roof` gives them, each a material for a `wall`.
- `shares`: optional. The [dwelling shares](#dwelling-shares) it may be divided into, each given once. Absent, it holds no dwellings. A class seeks dwellings of a building type only in a share the type lists, and a rent by dwelling whose rate gives both a building type and a share gives a share the type lists.
- `establishments`: optional. The [kinds of establishment](#kinds-of-establishment) it may house, each given once. Absent, it houses none. A baker's oven is a kind of establishment housed in a house, while a lord's oven, which the simulation treats differently, is a building type of its own.
- `share_establishments`: optional. The dwelling shares that may house only some of those kinds, each an object with `share`, one of the type's shares, given once; and `establishments`, the kinds it may house, each given once and one of the type's, and none if the list is empty. A share not listed may house them all. A household that runs an establishment in its home lives only in a share that may house it, so a baker does not move to a room.
- `stores`: optional. Its stores ([M20](mechanisms.md#m20-store)), each an object with `store`, a [kind of store](#kinds-of-store) that lies in buildings, given once; and `count`, optional, 1 if absent, the stores of the kind in each building, at least 1. Absent, it has no stores.
- `flows`: optional. The [flow goods](#flow-goods) it provides ([M10](mechanisms.md#m10-flow-good)), each an object with `good`, a flow good, given once; and `capacity`, at least 1, the quantity each building of the type provides each day, in thousandths of the good's SI unit or in items. Absent, it provides none.
- `ruin`: how a failed building falls to ruin. A ruin is a state of its plot, with a value of its own ([M40](mechanisms.md#m40-transfer-of-a-holding)). It has `years`, the years after it has failed in which a building becomes a ruin, by the material of its walls, one for each material the type allows for its walls, each an object with `material` and `years`, at least 1; and `rebuild`, the share of the build cost that rebuilding a ruin takes, in thousandths from 1 to 999.

### Costs and keepers

Every kind of work, whatever its form, has a cost to build and a condition, and names who keeps it, where its labour and goods come from and who starts it ([M55](mechanisms.md#m55-work)). No sum of money is a cost of its own: money is spent as the price of the goods bought, the wages and rations of the labour hired, or the price of a job let to a contractor, which covers the goods and labour the contractor supplies. A kind of work has, besides its `id` and `form`:

- `cost`: the cost of building a unit, an object with:
    - `unit`: the unit built: `each`, one work, such as a building, a gate or a well; `metre`, a metre of its length; `square-metre`, a square metre of its area; or `cubic-metre`, a cubic metre of earth moved.
    - `goods`: optional. The goods a unit takes, each with `good`, a [good](#goods) that is neither a flow good nor the money good; `quantity`, at least 1, in thousandths of its SI unit or in items; and `material`, optional, for a building type, a material the type allows for its roof or walls, for which alone the good is taken, as straw is for a thatched roof. No good is given twice for the same material, or twice without one.
    - `labour`: optional. The days of labour a unit takes, each with `occupation` ([M30](mechanisms.md#m30-occupation-and-posts)); `days`, in thousandths of a day, at least 1; and `material`, optional, as for goods. No occupation is given twice for the same material, or twice without one.
    - `per_season`: the most units built in a season, at least 1.
    - `season`: optional. The [mark](#marks) whose days are the season in which building goes on. Absent, the year.

  It gives goods or labour, or both.
- `upkeep`: optional. The upkeep of a unit in a year, an outlay. Absent, the work has no yearly upkeep and does not lose condition. An outlay is an object whose `kind` is `fixed`, with `goods` and `labour`, each optional and written as the cost's are, giving at least one of either; or `share`, a `share` of the build cost, of each of its goods and days of labour, in thousandths from 1 to 1000.
- `condition`: the condition of the works, in thousandths, an object with:
    - `fall`: required with yearly upkeep and otherwise absent. The fall in a year in which none of the upkeep is met, from 1 to 1000. The fall is in proportion to the share of the upkeep unmet.
    - `restore`: the outlay that restores a unit from nothing to 1000, in proportion for less.
    - `scaled`: the level below which the work's effect is scaled down, from 1 to 1000.
    - `failed`: the level at or below which the work has failed, below `scaled`.
- `keeper`: who keeps the works, paying any upkeep, an object whose `kind` is one of:
    - `fund`: the [fund](#funds) `fund` of the kind of actor `actor_kind`, with `otherwise`, optional, an object with the `actor_kind` and `fund` that keep the works in a settlement over which no actor of the first kind has jurisdiction, as a prince keeps the walls of a town without a commune. Absent, no one keeps them there;
    - `restricted`: a restricted fund of an actor of the kind `actor_kind`, which an endowment founds during a run ([Gifts and offerings](#gifts-and-offerings)). Some endowment given to the kind, as a body or by a share, is restricted to works of the kind: for a term to such a work, or with fixed purposes that are the building and upkeep of works of the kind;
    - `toll`: a toll granted for the purpose, the [levy](#levies) `levy` on goods passing works of the kind;
    - `levy`: those the work serves or fronts, by the [apportioned levy](#apportioned-levies) `levy`;
    - `labour`: those the work serves or fronts, by days of the [labour obligation](#labour-obligations) `obligation`, which is used on the upkeep of works of the kind;
    - `frontage`: each holder, for the stretch of the work along the holder's own land, for a kind that stands neither on a parcel nor at a point;
    - `holder`: the holder or tenant of the work, as its tenure names, as for an ordinary building;
    - `none`: no one.
- `labour_sources`: the sources of the labour that builds and keeps the works, in order, none given twice, each an object whose `kind` is one of:
    - `institution`: members of the keeper's [institutional household](#kinds-of-institutional-household), for a keeper that is a fund, or a restricted fund, of a kind of actor that keeps some kind of institutional household;
    - `owed`: labour owed ([M33](mechanisms.md#m33-labour-obligation)) by the labour obligations used on works of the kind, of which there is at least one, fed or not as each obligation gives;
    - `hire`: hire by the day or by the job, on the [terms of hire](#terms-of-hire) of each occupation the works need, each of which has a term by the day or the piece;
    - `contract`: a job let to a contractor, a builder's establishment of the [kind](#kinds-of-establishment) `establishment_kind`, which supplies the goods and labour for a price;
    - `hungry`: hire of the hungry, as relief, while the [condition](#conditions) `when` on a switch holds, as one a trigger sets.

  Present when the cost, the upkeep or the restoration gives labour, and absent otherwise.
- `goods_sources`: the sources of the goods that build and keep the works, in order, none given twice, each an object whose `kind` is one of `stock`, the keeper's own stock, for a keeper that holds goods: a fund, a restricted fund or the holder; `purchase`, purchase at a market ([M17](mechanisms.md#m17-market)); `compulsion`, the [compulsory purchase](#compulsory-purchases-and-sales) `compulsion`, of a good the works take; `levy`, the [levy](#levies) `levy`, taken in kind, so not stated in money; or `remittance`, the [remittance](#remittances) `remittance`, as a call in kind, so neither stated in money nor owed wholly in days of labour. Present when the cost, the upkeep or the restoration gives goods, and absent otherwise.
- `started_by`: optional. Who else starts a work of the kind, each given once: `command`, a command; `planned`, a feature the scenario marks as planned, with its builder; `private`, holders who build to let by the [private building rule](#private-building) ([M65](mechanisms.md#m65-private-building)), for a building type divided into dwellings; or `own-home`, households that build a home to live in by the same rule, for a building type that may be a single dwelling. The section declares the rule for either. The building step of a fund's surplus rule ([Funds](#funds)) and a benefaction ([Gifts and offerings](#gifts-and-offerings)) start works of the kinds they name, so a kind does not list them. Absent, nothing else starts one. In an assessment nothing is started or carried on.

### Effects

A work's effects are what it does while it stands ([M55](mechanisms.md#m55-work)). Each effect is whole while the work's condition is at or above the level of scaling, and is scaled down in proportion as the condition falls from there, to nothing at the level of failure: a capacity, a share or a rise is scaled, a multiple of travel time moves toward 1000, and a kind of leg holds until the work has failed. A work that has not been finished has no effect.

Some of what a work does is declared where it is read, not as an effect. A building type or open ground houses what its form lists, which is kinds of establishment, a market among them, stores, dwellings and flow goods, and the kinds of institutional household that name it. A [trigger](#triggers) reads a work's condition, and a kind of land depends on a work in condition ([Kinds of land](#kinds-of-land)), as a tract behind a dyke does. A standing that rests on a work, and a hazard that is the failure of a work, read its condition in the sections of those mechanisms.

`effects` lists the rest. No two of the same kind name the same field, hazard, source or channel, and a kind that names none is given once. Each is an object whose `kind` is one of:

- `route`: for a kind of the `segment` or `leg` form, what the work does to the street segment or leg it is a property of ([M22](mechanisms.md#m22-route-leg)). It has at least one of:
    - `leg_kind`: the [kind of leg](#kinds-of-leg) the segment or leg is while the work has not failed, which sets the modes that can use it, its tariff and its season, as a causeway makes a marsh a road. Absent, its own kind.
    - `capacity`: the tonnes of chargeable mass ([Goods](#goods)) it carries in a day, at least 1.
    - `time`: the multiple of a mode's travel time along it, in thousandths, from 1 to 1,000,000, as a paved street is quicker than a muddy one.
    - `closes`: true if the segment or leg is closed once the work has failed, as a fallen bridge closes its crossing. Absent, false, and a failed work's segment or leg has its own kind and nothing of the effect.
- `gateway`: for a kind that stands neither on a parcel nor at a point, the `tonnes` of chargeable mass a day, at least 1, that the work adds to the capacity of the gateway it stands at ([Kinds of gateway](#kinds-of-gateway)), as a quay does.
- `source` and `channel`: for a kind of the `water` form, a source or channel of the water network ([M56](mechanisms.md#m56-water-network)), whose capacity follows the work's condition: `source`, a [kind of water](#water-networks) that is a source, or `channel`, a kind of water that is a channel.
- `mitigation`: mitigation of the declared [ground field](#ground-fields) `field` where the work stands, as a drain or a pavement lessens contamination, with `share`, the share of the field's strength it takes away, in thousandths from 1 to 1000.
- `protection`: protection of the tract behind the work from the declared [flood](#hazards) named by `hazard`, with `share`, the share of the tract's yearly chance of the hazard it takes away, in thousandths from 1 to 1000. The chance rises as the work loses condition.
- `enclosure`: for a kind of the `fortification` form, the work sets what is inside and what is outside it, which the priors read ([M63](mechanisms.md#m63-prior)), and places the gates at which tolls are taken.
- `diversion`: for a kind of the `water` form, a harm to the outlets below the work: the `share` of the capacity of the source or channel it stands on that they lose, in thousandths from 1 to 1000, as a mill weir takes water from those downstream.
- `flooding`: a harm to the tract the work floods: a `rise` in its yearly chance of the declared [flood](#hazards) named by `hazard`, in thousandths from 1 to 1000, as a causeway that dams a marsh floods the land above it.

Absent, the work has none of these effects. The city document's [tracts](upper-layers.md#tracts) name the works that protect or flood them.

### Street ranks

A street rank is a class of street, such as a high street, a street or a lane, which priors and building rules read ([M54](mechanisms.md#m54-building-rule), [M63](mechanisms.md#m63-prior)): the height allowed to a building, the encroachment tolerated on a street, and the width of a street the generator lays out. The ranks are listed highest first. A rank has only an `id`. A street segment's `rank` in the city document ([layers.md](layers.md#street-nodes-and-street-segments)) is checked against them when a city is validated against the ruleset ([validation.md](validation.md#ruleset-keys)).

### Standings

A standing is a named bundle of rules that a place holds ([M52](mechanisms.md#m52-standing)), such as a borough's charter or the right to hold a market. A standing is a [switch](#switches) held for each place: the switch's value for a place says whether the place holds the standing, and what the standing grants, such as an actor and its offices, levies abolished, capped or created, markets and fairs, the civic status of residents, or the tenures and statuses allowed, is conditioned on the switch where each is declared. A transition that only residence in a chartered town allows names the standing in its `when`. The switch's setters and triggers set it by scenario, by command, and by the grantor's rule, as a trigger whose condition counts the place's households or revenue. A standing gives the rest:

- `id`: the switch, declared in `time.json` and held for each place.
- `held`: the values of the switch under which a place holds the standing, at least one, each given once, and not every value.
- `scope`: the places that hold it: `settlement`, `district`, a district or ward, or `rural-unit`.
- `suburbs`: optional, false if absent. For a standing of settlements, true if it covers building outside the wall.
- `radius`: optional. The protected radius, in metres, at least 1, within which no second market may be granted.
- `grantor`: optional. The [kind of actor](#kinds-of-actor) that grants it. Absent, no actor grants it, and only the switch's setters and triggers set it.
- `confirmed`: optional, false if absent. True if the grantor's overlord must confirm a grant, for a standing with a grantor.
- `grantee`: optional. Who it is granted to, an object whose `kind` is `actor`, an actor of the kind `actor_kind`, such as a body of residents, a ruler or a lord; or `ward`, the ward that holds it, for a standing of districts. Absent, no one.
- `gained`: optional. The ways it is gained besides the switch's setters and triggers, each given once, each an object whose `kind` is one of:
    - `petition`: by petition, for a standing with a grantor and a grantee that is an actor, at a `price`, an object whose `kind` is `lump`, a lump sum of `money`, in base units, at least 1, which the grantee finds `from` a `fund` of its own or from its members by the [apportioned levy](#apportioned-levies) `levy`, paid to the grantee's kind, and pays into the grantor's [fund](#funds) `fund`; or `yearly`, a yearly sum for ever, the [remittance](#remittances) `remittance`, which stands for the standing and is paid by the grantee's kind to the grantor's;
    - `foundation`: by foundation ([M53](mechanisms.md#m53-foundation)), as the package of some [foundation template](#foundations) begins with it;
    - `work`: by the presence of a work of the [kind](#kinds-of-work) `work` in condition, such as a wall, a quay or an endowed temple.
- `requires`: optional. What a place must have to gain and keep it, at least one of: `standings`, other standings, each given once, none of which requires this one, directly or through others; `households`, the least number of households, at least 1; and `offices`, true if it must have enough households of a class to fill the offices the standing switches.
- `lost`: optional. The ways it is lost besides the switch's setters and triggers, each kind given once, each an object whose `kind` is one of:
    - `revoked`: revoked by the grantor or an overlord, for a standing with a grantor;
    - `arrears`: revoked after `terms` of arrears of its yearly sum, at least 1, for a standing bought by one;
    - `offices`: lapsed when the offices it switches go unfilled, which is when every place in them is still empty after an [occasion to fill it](#unfilled-places);
    - `market`: lapsed when its market draws no sellers for `years`, at least 1;
    - `work`: lapsed when the work it rests on fails, for a standing gained by a work;
    - `removal`: for a standing granted to an actor, ended when an overlord removes the actor that holds it, with the households attached to that actor ([M62](mechanisms.md#m62-movement-of-persons-and-households)).
- `player`: optional. In Scenario mode, what the player may do with it, each given once: `seek`, by petition, for a standing gained by one; or `give`, as its grantor, for a standing with one. Absent, neither.

Which place holds which standing is a fact of the city document, and run state once a run changes it.

### Kinds of settlement

A kind of settlement is a named set of standings, the key of priors and of many parameters, such as the intervals of survey, the rates of hire and of rent, and the ways a levy is collected. The kinds are tried in order, and a place is of the first whose standings it holds every one of, so a kind with no standings, listed last, takes every place not of an earlier kind. A kind has:

- `id`;
- `standings`: optional. Its [standings](#standings), each given once, all of one scope. Absent, none.

A kind whose standings include every standing of an earlier kind is refused, since every place that holds them is of the earlier kind.

### Building rules

A building rule says what may be built in a jurisdiction or in the places that hold a standing, and how plots and buildings there may be altered ([M54](mechanisms.md#m54-building-rule)). Heights are in centimetres, other lengths in decimetres, and shares in thousandths. A building rule has:

- `id`;
- `when`: optional. A [condition](#conditions) on a switch, under which the rule is in force. Absent, it always is.
- `over`: where it applies, an object whose `kind` is `jurisdiction`, the jurisdiction of each actor of the [kind of actor](#kinds-of-actor) `actor_kind`; or `standing`, each place that holds the [standing](#standings) `standing`, which is granted to an actor, as that actor's rule.
- `limits`: optional. Its limits on new building, each optional:
    - `heights`: the height allowed on streets of a [rank](#street-ranks), each rank given once, in `centimetres`, the unit of a structure's height in the city document ([layers.md](layers.md#structures)), `storeys` or both, each at least 1. A rank not listed has no limit.
    - `roof` and `wall`: the [materials](#materials) the part may be of, each given once. Absent, any the building type allows.
    - `statuses`: the forms allowed to holders of a [status](#statuses), each status given once, limiting at least one of: `storeys`, at least 1; `roof`, its materials, each given once; and `bays`, at least 1.
    - `coverage`: the share of a plot that may be covered, from 1 to 1000. Absent, all of it.
    - `fronts`: the work required on the street front of a building on streets of a rank, each rank given once, a `work` that is a [kind of work](#kinds-of-work) on a street segment, such as a portico or paving.
    - `separation`: what separates buildings, an object whose `kind` is `gap`, a least gap of `decimetres`, at least 1; or `detached`, no shared walls and no gap required. Absent, buildings may share walls.
    - `barred`: the kinds of work barred from its places, such as a cemetery inside a town, each given once.
    - `distances`: the least distance, in `decimetres`, at least 1, of each kind of `work` at a point, such as a cesspit, from the boundary of its plot, each kind given once.
    - `equipment`: the equipment kept against fire, each an object giving who keeps it, `by`, `household` or `ward`; the `good`, which is not a flow good; and its `quantity`, at least 1. Each good is given once for each keeper.
- `changes`: optional. The changes of plot it governs, each a command, each change given once, each an object with:
    - `change`: `divide`, dividing a plot; `join`, joining plots; `back`, building on the back of a plot; `garden`, turning a plot to garden; `over-street`, building out over a street; `outside`, building outside the gates or on field land; `made-ground`, making ground from water; or `demolition`.
    - `allowed`: optional, false if absent. Whether it is allowed.
    - `consent`: optional. For an allowed change, the kind of actor whose consent it needs.
    - `levy`: optional. The [levy](#levies) paid as a fee for an allowed change, or as a fine for a refused one ([M42](mechanisms.md#m42-levy)). The levy names its payer and payee.
    - `frontage`: optional. For `divide`, the least frontage of a part, at least 1.
    - `jurisdiction`: optional. For `outside`, the kind of actor in whose jurisdiction the building then lies. Absent, the jurisdiction it lay in.
    - `security`: optional, false if absent. For an allowed `demolition`, whether the holder must give security to rebuild.

  A change not listed is allowed without consent, fee or fine.
- `encroachment`: optional. The encroachment it tolerates, at least one of:
    - `streets`: on streets of a rank, each rank given once, the width lost in a `decade` and the least width left, `floor`, each at least 1;
    - `ground`: on public ground, such as a market place, the `share` that may be built over, from 1 to 1000.

  Each also gives, optionally, the yearly `fee` for each metre of frontage and the cost of a `clearance`, each in base units, at least 1. Without a fee, encroachment is charged nothing; without a cost of clearance, it is never cleared. Absent `encroachment`, none is tolerated.
- `after_hazard`: optional. What follows a hazard ([M58](mechanisms.md#m58-hazard)), an object whose `kind` is `rebuild`, rebuilding as before; or `replan`, with, each optional: `widen`, the width in `decimetres`, at least 1, to which streets of a rank are widened, each rank given once; `firebreaks`, the width of the strips cleared as firebreaks, at least 1; `moved`, the statuses of the holders moved elsewhere, each given once; and `compensation`, false if absent, true if those who lose land are compensated. Absent, rebuilding as before.
- `compliance`: optional. The share of builders who comply, from 1 to 1000. Absent, 1000.

### Foundations

A foundation template is the way an actor of a kind founds a new settlement, district or village: a layout, a package of terms and a way of peopling it ([M53](mechanisms.md#m53-foundation)). A foundation is a command in Scenario mode, a dated event of a scenario, or in Builder mode a request to the generator, each naming a template. Who moves to the place is decided by the movement of households ([M62](mechanisms.md#m62-movement-of-persons-and-households)). A template has:

- `id`;
- `when`: optional. A [condition](#conditions) on a switch, under which the template may be used. Absent, it always may.
- `founder`: the [kind of actor](#kinds-of-actor) that founds with it. The lots of its places are granted by the kind's [grants](#grants) at a foundation.
- `founds`: the places it founds: `settlement`, `district` or `rural-unit`.
- `partners`: optional. The founder's partners, each an object with an `actor_kind`, a kind of actor other than the founder, given once, and its `share` of the outlay and of what the place returns, in thousandths, at least 1. The founder's share is what the partners' leave, at least 1. Absent, none.
- `agent`: optional. The founder's agent, such as a locator, and what the agent receives, an object whose `kind` is one of:
    - `office`: the founder's [office](#offices) `office`, paid by a holding free of dues that one of the founder's grants makes with the office;
    - `headship`: the headship of the place, the office `office`, with a `share` of the place's fines, in thousandths from 1 to 1000;
    - `facility`: the right to a facility of the [kind of work](#kinds-of-work) `work`, such as a mill or an oven, which stands on a parcel.

  Absent, none.
- `land`: the ways the founder may come by the land, at least one, each kind given once, each an object whose `kind` is `in-hand`, the founder's own land in hand; `bought`, bought at its value ([M40](mechanisms.md#m40-transfer-of-a-holding)), the price paid to those who held it; or `taken`, with `admitted`, optional, false if absent, true if those who held it, who lose their holdings, are admitted as settlers.
- `layout`: optional. The layout asked of the generator, as priors ([M63](mechanisms.md#m63-prior)), each field optional: `grid`, the module of a grid, in decimetres, at least 1, absent for no grid; `lots`, with `unit`, what a lot is, `house`, a house plot, `garden` or `arable`, a measure of arable, its `area`, in square metres, at least 1, and `quarters`, optional, the quarters of settlers whose heads hold a [status](#statuses), each an object with the `status`, given once, and the `area` of a lot there, at least 1, absent for streets and reserved sites alone; and `reserved`, the kinds of work whose sites are reserved, such as a market place, a church or the founder's house, each standing on a parcel and given once. A layout with lots needs a grant by the founder at a foundation. Absent, the generator's own.
- `package`: optional. The terms offered, each field optional: `standings`, the [standings](#standings) the place begins with, each given once, of the places it founds and gained by foundation; `exemption`, the years for which the lots' dues are remitted, at least 1; and `build_within`, the years within which a lot must be built on or revert, at least 1, absent if a lot never reverts.
- `outlay`: optional. The founder's outlay, each field optional: `works`, the works it must build ([M55](mechanisms.md#m55-work)), each with a `work`, a kind of work given once, and a `count`, at least 1; and `clear`, the land it must clear ([M14](mechanisms.md#m14-land-use)), each with a `conversion`, a [conversion of land](#conversions-of-land) given once, and `hectares`, at least 1. The works are built and the land cleared as any work or conversion is.
- `settlers`: the ways the place is peopled, at least one, each kind given once, each an object whose `kind` is one of:
    - `offer`: an open offer, which adds the package's terms to the pull on migrants;
    - `discharge`: discharge from the founder's [institutional households](#kinds-of-institutional-household) of the kind `institution`, whose members leave to a new household here with a bounty or a grant, as its exit gives, with `fund`, the founder's [fund](#funds) that pays the bounty, given exactly where the exit pays one;
    - `quota`: a quota of `households`, at least 1, laid on each existing body of the kind of actor `actor_kind`, which has members, filled by volunteers and settled as a body of its own;
    - `service`: holdings assigned for service to households whose heads hold one of the `statuses`, at least one, each declared and given once;
    - `trades`: free lots given to invited trades, the `occupations`, at least one, each declared and given once;
    - `movement`: a dated movement the scenario gives.
- `allotment`: optional. The order in which lots are allotted, as grants: `lot`, by lot; `rank`, by rank; or `arrival`, in order of arrival. Absent, in order of arrival.

### Water networks

A water network is the sources, channels and outlets through which a daily flow of water is allotted ([M56](mechanisms.md#m56-water-network)). An outlet is a facility, whose capacity in a [flow good](#flow-goods) the network sets, or an area of irrigated land, whose crop reads the water it received. A network is features of the city document's water and of the region's channels, each of a kind of water, with an owner. A source's capacity by month, and a well's depth to water, are facts of the town; the year's factor on a source's capacity is [harvest variation](#harvest-variation)'s. Water drawn at an outlet is the flow good's first transfer, with its fee ([Flow goods](#flow-goods)), and the upkeep of a channel is laid on its users by its [keeper](#costs-and-keepers). `water` has:

- `kinds`: the kinds of water, each with an `id` and a `role`, what it is in a network, an object whose `kind` is one of:
    - `source`: a source, such as a spring, a well or a river's headworks, with `drinkable`, optional, false if absent, true if its water is fit to drink, and `well`, optional, false if absent, true for a well, whose depth to water is a fact of the town. A cistern is a [store](#kinds-of-store), not a source.
    - `channel`: a channel, such as a canal, an aqueduct or a conduit, whose capacity follows the condition of the work that it is ([M55](mechanisms.md#m55-work)), with, each optional: `loss`, the share of its flow lost whatever the staff, in thousandths from 1 to 1000; `staffed`, the further loss that falls with the staff posted to the network: its `share` with no staff, in thousandths from 1 to 1000, the `posts` for each thousand cubic metres a day that remove it, at least 1, and their `occupation`; and `navigation`, for a channel that is also a leg for boats ([M22](mechanisms.md#m22-route-leg)): its `leg_kind`, a [kind of leg](#kinds-of-leg) on water, and the least `flow` at which boats pass, in cubic metres a day, at least 1. The two losses come to at most 1000.
    - `outlet`: an outlet, with `serves`, an object whose `kind` is `facility`, such as a fountain or a bath, with `good`, a flow good, and `drawn`, optional, true if absent, false if households do not fetch the good there, as at a pipe into a bath or a tank that feeds fountains; or `land`, an area of irrigated land; and `class`, its class of priority: `public`, public basins and baths; `institution`, institutions; or `grant`, private grants.
    - `body`: a body of water that is neither source, channel nor outlet, such as a river, a harbour or a pond.
- `allotment`: optional. How a network's flow is allotted among its outlets, an object whose `kind` is `priority`, by the `classes` given, highest first, each given once, and every class some kind of outlet is of among them, and from the head within a class; `head`, in order from the head; or `shares`, by fixed shares, which the city document gives each outlet. Absent, in order from the head.
- `turns`: optional, false if absent. True if in a short year the outlets take the flow by turns, rather than in the allotment's order.
- `grants`: optional. Private grants of water to a holding: `fee`, optional, the [levy](#levies) paid for one, a [due](#dues) with no `tenure`, which is charged on the holdings the city document names, here those with grants, and owed by whoever holds each, free if absent; and `lapses`, optional, what ends one, each given once, `death`, its holder's death, or `sale`, the sale of its holding, standing if absent. Absent, none are made.
- `fees`: optional. The fees laid on the kinds of establishment that draw heavily, each a [direct levy](#direct-levies) whose payer is the establishments of a [kind](#kinds-of-establishment), which it marks as drawing heavily. Each levy, and each kind, is given once. Absent, none.
- `cut`: optional. Who may cut a network at its head, each given once: `command`, `scenario` or `hazard` ([M58](mechanisms.md#m58-hazard)). Absent, no one.

### Ground fields

A ground field is a quantity that varies over the ground ([M57](mechanisms.md#m57-ground-field)), such as contamination, crowding, fire risk or endemic harm. Inside the plane it is a grid, and each rural unit carries one value for each field.

- `id` identifies the field.
- `sources` lists at least one contribution. Each entry gives its `strength`, a positive amount in the field's own units, and its `reach` in metres, zero to confine it to the source. If it gives a `season`, it contributes on the days of that [calendar mark](#marks). Otherwise it contributes all year. The `source` object has a `kind` and fields for that kind.
    - `work` names a [kind of work](#kinds-of-work) in `work`, such as a building type, a cemetery or a cesspit.
    - `establishment` names a [kind of establishment](#kinds-of-establishment) in `establishment_kind`, such as a tannery or a bakery.
    - `household-waste` names a `good` made by a [per-head recipe](#recipes) and gives a non-negative `threshold` in thousandths of the good's SI unit or in items. The strength is per unit of stock held beyond the threshold.
    - `unpaved-street` and `undrained-street` each contribute where a street lacks paving or drainage, respectively.
    - `slow-canal` names a [kind of water](#water-networks) of the channel role in `channel`. Its `max_speed`, in millimetres per second, is the greatest current speed at which it contributes.
    - `standing-water` names a [kind of water](#water-networks) of the body role in `body`, such as a pond.
    - `land` names a [kind of land](#kinds-of-land) in `land_kind`, such as marsh.
    - `crowding` contributes its strength per person per square metre of dwelling floor area.
    - `material` names a building's own [material](#materials) in `material` and gives the `part`, either `roof` or `wall`. The material must allow that part.
- `mitigation` optionally lists what lessens the field besides works' [mitigation effects](#effects). Each entry gives the `share` of the field's strength it takes away at full effect, in thousandths from 1 to 1000. The `by` object has a `kind` and fields for that kind.
    - `posts` names the [occupation](#occupations) in `occupation`, such as for cleaning streets or emptying pits. It gives the number of filled `posts` needed for full effect, at least 1.
    - `waste-removal` names a `good` made by a [per-head recipe](#recipes) and has full effect when all of it is sold or carried away.
    - `distance-rule` applies where there is compliance with a [building rule](#building-rules). The `rule` names a rule that sets at least one distance.
- `recompute_days` optionally sets the period in days over which changed tiles are scheduled for recomputation, at least 1. Absent, the simulation's schedule applies.

### Hazards

Each hazard ([M58](mechanisms.md#m58-hazard)) has an `id`, optional `dates` on which the scenario fixes occurrences, and an `event` object with a `kind`. Dates are [dated days](#dates). Without dates, all occurrences follow the event's start rules.

- `fire`:
    - `field` names the [ground field](#ground-fields) measuring fire risk. The yearly chance of ignition per building is `ignition` plus `per_field_unit` times the local field value, capped at 1,000,000. Both numbers are in millionths, from 0 to 1,000,000. Optional `ignition_by` overrides `ignition` with the `chance` of the first matching entry. An entry gives a building type in `building`, a calendar mark in `season`, or both.
    - `spread` is the hourly chance of passing to an adjoining building, in thousandths from 0 to 1000. Optional `spread_by` overrides it with the `chance` of the first matching entry. An entry gives one or more of the receiving building's `roof` and `wall` materials, `max_gap` (the greatest gap or street width between the buildings, in decimetres, with zero matching buildings that touch) and `wind` (the calendar mark for a season with those wind conditions). All given selectors must match.
    - `response` optionally lists groups that turn out. Each has `from`, an object whose `kind` is `institution`, with the kind of institutional household in `institution`, whose `work` supplies the hours already allotted to posts; `duty`, with a labour `obligation` owing hours for a duty post; or `householders`, with the building `rule` that requires equipment. The `delay` is in hours from ignition, with zero for an immediate response. The `method` is an object whose `kind` is `water`, with the outlet `reach` in metres, at least 1, or `pull-down`. The `reduction` is the fall in the hourly spread chance per responder-hour, in thousandths from 1 to 1000. Absent, no one turns out.
    - `deaths` is the share of occupants who die in affected buildings, in thousandths from 0 to 1000. Buildings burnt or pulled down become ruins, surviving households are displaced and goods outside fireproof stores are lost.
- `flood`: `chance` is the baseline yearly chance per [tract](upper-layers.md#tracts), in thousandths from 0 to 1000. Works alter that chance through their [effects](#effects). `damage` is the damage to the tract.
- `work-failure`: `work` names the kind of work whose condition starts the event when it reaches the failure level of that kind. The kind of work must have a `protection` or `flooding` effect. `damage` is the damage to the tract. Optional `remedies` names a [rule of default](#rules-of-default) for the debt the work's keeper owes those who lost crops and goods. The kind of work must have a keeper if remedies are given. The rule must count days and may use only steps that apply to a one-off unsecured debt for damages owed by a keeper. It cannot use `guarantors`, `keep`, `eviction` or `service`. Absent, no one is liable.

Damage to a tract destroys the standing crop, closes legs through it and displaces the share of households given by `displaced`, in thousandths from 0 to 1000. Its `land` object has a `kind` of `out-of-use`, with `years` of at least 1; `lost`, permanently out of use; or `restore`, recovering by the [kind of land](#kinds-of-land)'s flood recovery.

A [trigger](#triggers) can set a switch on the share of buildings or land a declared hazard destroyed. The relief and rebuilding measures are declared where they are applied.

### Campaigns

A campaign ([M59](mechanisms.md#m59-campaign)) calls people away from a settlement for armed service. Each campaign gives:

- `id` and `actor_kind`, the [kind of actor](#kinds-of-actor) that calls it, which may be seated outside.
- `dates`, optional [dated days](#dates) fixed by the scenario. `season` names a [calendar mark](#marks) for the season of service. An optional `chance` from 1 to 1000 gives the yearly chance in that season, in thousandths. `command`, false if absent, allows a command to call it. The campaign needs at least one way to start and gives its term in `days`, at least 1.
- `service`, optional calls on people who owe service. Each gives an `obligation` with the [labour use](#labour-obligations) `armed-service`. An obligation owed to an actor or an office belongs to the calling kind of actor. Each call gives the `share` called, in thousandths from 1 to 1000, with optional labour `group` and `status` selectors. For each person and obligation, the first matching call applies.
- `companies`, optional [terms of hire](#terms-of-hire) for hired companies, and `units`, optional [kinds of institutional household](#kinds-of-institutional-household) for standing units. Each list gives each kind at most once. At least one of `service`, `companies` and `units` must have an entry.
- `capital`, optional. Each entry gives a stocked capital `good`, its `quantity`, and optional `crew` per unit of the good, each entry giving an `occupation` and `persons`, at least 1. `porters`, if given, is the number of porters per hundred people serving, at least 1.
- `rations`, at least one. Each gives a stocked `good` and its daily `quantity` per person. The `source` object has a `kind` of `household`, from the household's stock, `creditor`, from the creditor's stores, `pay`, bought out of pay after `after_days` on the household's stock, or `compulsory`, procured through the [compulsory purchase](#compulsory-purchases-and-sales) in `purchase`. The customary term for `pay` is at least one day and ends before the campaign ends. The compulsory purchase buys the ration good at no price for the calling actor during this campaign.
- `deaths`, the share of those serving who die, and `captured`, the share of survivors captured, both in thousandths from 0 to 1000. Optional `defeat` gives its `chance` in thousandths from 0 to 1000, its `death_multiplier` in thousandths from 1000 upwards, and the fraction of returns on defeat in `returns`, in thousandths from 0 to 1000. The death share is capped at 1000 after applying the multiplier.
- `returns`, optional. These are the returns at full outcome:
    - `captives` gives `per_hundred`, the number brought back per hundred people serving, at least 1, and their `bond`, whose [entry](#bonds) includes `captives`. If absent, no captives are brought back.
    - `actor_plunder` gives the actor's total and `service_plunder` the amount per person who served. Each is a list of objects with `kind` of `good` and a stocked `good` and `quantity`, or `money` with an `amount` in base units, at least 1.
    - `remittance` has `kind` of `begin` or `raise` and names a standing `remittance` in goods or money from the outside world to the calling actor. `raise` gives the `increase` as a share of the previous amount, in thousandths, at least 1.
    - `transitions` names [status transitions](#transitions) with the `campaign` prompt, which gives the share of those who served who make each transition. `grants` names [grants of land](#grants) made by the calling actor without an occasion of their own. Each list gives each declaration at most once.

Every campaign quantity of goods is positive, in thousandths of the good's SI unit or in items. Each captive bond needs a campaign that returns captives under it. Each `campaign` transition needs a campaign that names it, and one of the campaigns that names it must return captives if the prompt counts them. Each `armed-service` obligation that owes days needs a campaign that calls on it. Duties of keep are exempt from this requirement and cannot be named in a campaign's `service`.

### Private building

The private building rule is how a town grows and shrinks without commands ([M65](mechanisms.md#m65-private-building)). At each monthly pass, for each district and building type that it starts, holders build, divide, join or let decay ordinary buildings by whether the type's dwellings are short or in surplus there. It does not run in an assessment. Only a type started by `private` is built to let: a holder builds it when its rent, the rent by dwelling of the [dues](#dues) at the occupancy the district's shortage leads the holder to expect, repays its build cost ([Costs and keepers](#costs-and-keepers)) within the payback years, so a type whose rent can never repay its cost is never built to let. Households of stated classes also build homes to live in, by `own_homes`. Each site, change of plot and encroachment is made only where the [building rules](#building-rules) allow it, and pays the fee or fine they give; the generator places the building by the priors for its district ([M63](mechanisms.md#m63-prior)). The rule has:

- `months`: the months over which the shortage of each type in a district, the households seeking it that have not found it against its dwellings standing empty, is averaged, at least 1. An empty dwelling counts against a household only if it is large enough for it ([M62](mechanisms.md#m62-movement-of-persons-and-households)).
- `payback`: the years within which the rent must repay the build cost, at least 1.
- `households`: optional. The [classes](#classes) whose households build, each given once, paying from what their [ladder of wants](#ladders-of-wants) puts toward an asset of the kind `building`, which some ladder of the class or of one of its grades does.
- `actors`: optional. The [kinds of actor](#kinds-of-actor) that build, each given once, paying from the building step of a [fund](#funds)'s surplus rule, which some fund of the kind has for a kind of work the rule starts.

  At least one of `households` and `actors` is given.
- `loans`: optional. The [kinds of loan](#kinds-of-loan) a builder may borrow on ([M48](mechanisms.md#m48-loan)), each given once. Absent, none.
- `tenants`: optional, false if absent. Whether a tenant may build on a rented plot.
- `sites`: where holders build, in order of preference, at least one, each given once: `divide-building`, dividing an existing building into more dwellings; `vacant`, a vacant lot; `back`, the back of a plot; `storey`, an added storey; `divide-plot`, dividing a plot; `over-street`, over the street; `public-ground`, on public ground; or `outside`, lots along the roads outside the gates.
- `own_homes`: optional. The households that build a home to live in, as their own building, for a kind of work started by `own-home`. It need not repay its cost, so a type that would otherwise be built only by a plan or a command, such as a great house, can be built by those who will live in it and not by landlords. Absent, none do. It has:
    - `classes`: the [classes](#classes) of those households, at least one, each given once. Some ladder of the class or of one of its grades both puts money toward an asset of the kind `house` or `building` and has a step of dwelling that is the whole of a type started by `own-home`;
    - `months`: the months for which a household has looked for a home that suits it before it builds, at least 1. It builds the dearest step of dwelling its ladder reaches that is the whole of a type started by `own-home`;
    - `sites`: the ways it may build, in order of preference, at least one, each given once: `vacant`, on a vacant lot that it holds or buys; or `replace`, in place of a ruin or a poorer building that it buys and clears. It never clears a home that it already owned;
    - `sitting_tenants`: optional, false if absent. Whether a building with tenants may be bought and cleared, for which `replace` is among the sites. They are displaced ([Movement](#movement)).

  The household pays the price of the lot or building to its seller, any levy on the sale that falls on the buyer to whoever the levy is paid to, any fee for clearing it as the building rule gives, and the wages, goods or contract price of the work to those who supply them, from the money its ladder has put toward a home and any loan of the kinds in `loans`. [M65](mechanisms.md#m65-private-building) says what follows when it runs short of money before the home is finished.
- `surplus`: optional. What holders do when a type's dwellings in a district have stood empty beyond a `share`, in thousandths from 1 to 1000, for `months`, at least 1: the `responses`, at least one, each given once, each with a `response` and the `share` of holders that make it, at least 1, the shares coming to at most 1000, the rest doing nothing. A response is `decay`, stop paying upkeep and let the building decay; `join`, join it to a neighbour; `rebuild`, rebuild it as a type that is short; or `clear`, clear the plot to garden or yard. Absent, nothing.
- `establishments`: optional. When a household opens an establishment of a kind: where the households of a district go further than `distance`, in metres, at least 1, to the nearest of the kind; and, where `markets` is true, false if absent, where a market is short of its goods. The household's members follow one of the kind's occupations and it has the capital; it opens in empty premises or a new building, by the payback test with the establishment's expected takings in place of rent. Absent, households open none of themselves.

Joining, dividing and clearing change holdings and geometry and move nothing but a fee or fine under a building rule. A building left to decay moves nothing. Benefactions and the building steps of funds start the kinds of work they name themselves ([Costs and keepers](#costs-and-keepers)).

### Checks

Loading checks each material, in the order of its fields, and reports the first failure, naming the field: its parts are at least one, each given once.

Loading checks each kind of work after the materials, in the order of its fields, and reports the first failure, naming the field. Of the forms, only a building type and open ground have fields to check. Open ground's kinds of establishment are each given once and declared. A building type's fields are checked so:

- Its storeys: the least is at least 1, and the most at least the least.
- Its roof and walls: each allows at least one material, each given once, declared and a material for the part, and the default is one of those allowed.
- Its shares: each given once and declared.
- Its kinds of establishment: each given once and declared.
- Its shares that house only some of them: each one of its shares, given once, and each kind given once and one of the type's.
- Its stores: each kind given once, declared and lying in buildings, with a count of at least 1.
- Its flows: each good given once, declared and a flow good, with a capacity of at least 1.
- Its ruin: years of at least 1 for each material it allows for its walls, each given once and none for another material, and a share to rebuild from 1 to 999.

Every kind of work's costs and keepers are then checked so:

- Its cost gives goods or labour. Each good is declared and neither a flow good nor the money good, with a quantity of at least 1; each occupation is declared, with days of at least 1; no good or occupation is given twice for the same material; and a material is given only for a building type, which allows it for its roof or walls. The most built in a season is at least 1, and the season is a declared mark.
- Its restoration and any yearly upkeep each give goods or labour, checked as the cost's are, or a share from 1 to 1000.
- Its condition: the fall is given only for a kind with yearly upkeep, and is then required. The fall and the level of scaling are each from 1 to 1000, and the level of failure is below the level of scaling.
- A labour keeper, a fund's upkeep charge and a labour obligation used on upkeep each require the kind of work to have yearly upkeep. A fund that keeps declared kinds of work can follow an upkeep step if it keeps a kind with yearly upkeep or has an upkeep charge.
- Its keeper: a fund is one that the kind of actor declares, as is a second one in `otherwise`, which is of a different kind of actor; a restricted fund's kind of actor is declared and is given an endowment restricted to works of the kind; a toll is a declared levy on goods passing works of the kind, and a levy an apportioned one; a labour obligation is declared and used on the upkeep of works of the kind; and only a kind that stands neither on a parcel nor at a point is kept along its frontage.
- Its sources of labour: given when, and only when, its cost, upkeep or restoration gives labour, and none given twice. The keeper's institution needs a keeper that is a fund, of the first kind of actor or the second, or a restricted fund, of a kind of actor that keeps some kind of institutional household; owed labour needs a labour obligation used on works of the kind; hire needs a term of hire by the day or the piece for each occupation the works need; a contractor is a declared kind of establishment; and the hungry are hired under a condition on a switch, checked as any condition is.
- Its sources of goods: given when, and only when, its cost, upkeep or restoration gives goods, and none given twice. The keeper's stock needs a keeper that is a fund, a restricted fund or the holder. A compulsory purchase is declared, is a purchase, not a sale, and buys a good the works take; a levy and a remittance are declared and not stated in money, and a remittance is not owed wholly in days of labour.
- Who starts it: each given once, and the private building rule only for a building type.
- Its effects: no two of the same kind name the same field, hazard, source or channel, and a kind that names none is given once. An effect on a route is for a work on a street segment or a leg, and gives a kind of leg, a capacity, a time or a closure; its kind of leg is declared, its capacity at least 1 and its time from 1 to 1,000,000. An effect on a gateway is for a work that stands neither on a parcel nor at a point, and adds at least 1 tonne. A source, a channel and a diversion are for a water feature. Mitigation names a declared ground field. Protection and flooding name declared floods. Only a fortification encloses. Every share and rise is from 1 to 1000.

Loading checks each standing after the kinds of work, in the order of its fields, and reports the first failure, naming the field:

- Its switch is declared and held for each place.
- Its values held are at least one, each given once and a value of the switch, and not every value.
- Only a standing of settlements covers building outside the wall, and its radius is at least 1.
- Its grantor is a declared kind of actor, and only a standing with a grantor needs confirmation.
- Its grantee is a declared kind of actor, or a ward, for a standing of districts.
- Its ways of gain: each given once. A petition needs a grantor and a grantee that is an actor; a lump sum is at least 1, comes from a fund of the grantee's kind or from an apportioned levy paid to the grantee's kind and, where it is apportioned to a body, apportioned among the members of the grantee's kind, and is paid into a fund of the grantor's kind; and a yearly sum is a declared remittance that stands for the standing and is paid by an actor of the grantee's kind to an actor of the grantor's kind. A work is a declared kind of work.
- What it requires: something; other standings each given once, declared, and not the standing itself or one that requires it, directly or through other standings; and a number of households of at least 1.
- Its ways of loss: each kind given once. Revocation needs a grantor, arrears a yearly sum, with terms of at least 1, a lapse with the work a way of gain by a work, and removal a grantee that is an actor; a market's years are at least 1.
- The player: each given once; the player seeks a standing gained by petition, and gives one with a grantor.

Loading checks each kind of settlement after the standings, and reports the first failure, naming the field: its standings are each given once, declared and of one scope, and no earlier kind's standings are all among them.

Loading checks each building rule after the kinds of settlement, in the order of its fields, and reports the first failure, naming the field:

- Its condition, checked as any condition is.
- Where it applies: a declared kind of actor, or a declared standing granted to an actor.
- Its limits: each street rank declared and given once; a height gives metres or storeys; each material declared, given once and a material for the part; each status declared and given once, limiting storeys, roof or bays; a front's work on a street segment; a barred work declared and given once; a distance's work at a point and given once; equipment a declared good that is not a flow good, given once for each keeper. Every number is at least 1, and the coverage at most 1000.
- Its changes of plot: each change given once; a consent only for an allowed change; a frontage only for dividing, a jurisdiction only for building outside, and security only for an allowed demolition; each kind of actor and levy declared; and a frontage of at least 1.
- Its encroachment: something tolerated; each street rank declared and given once; each width, fee and cost of clearance at least 1; and a share from 1 to 1000.
- What follows a hazard: each street rank declared and given once, each width at least 1, and each status moved declared and given once.
- Its compliance from 1 to 1000.

Loading checks each foundation template after the building rules, in the order of its fields, and reports the first failure, naming the field:

- Its condition, checked as any condition is, and its founder a declared kind of actor.
- Its partners: each a declared kind of actor other than the founder, given once, with a share of at least 1, the shares coming to less than 1000.
- Its agent: an office is one of the founder's, and one of the founder's grants is made with it; a headship is a declared office, with a share from 1 to 1000; and a facility is a declared kind of work on a parcel.
- Its land: at least one way, each kind given once.
- Its layout: a grid of at least 1; lots need a grant by the founder at a foundation, and have an area of at least 1 and quarters of declared statuses, each given once, with areas of at least 1; and reserved sites are declared kinds of work on a parcel, each given once.
- Its package: its standings each given once, declared, of the places it founds and gained by foundation; and its years each at least 1.
- Its outlay: its kinds of work and conversions of land declared and each given once, with counts and hectares of at least 1.
- Its settlers: at least one way, each kind given once. A discharge is from a declared kind of institutional household kept by the founder, whose exit sends a member to a new household here with a bounty or a grant, and names a fund of the founder exactly where the exit pays a bounty. A quota is laid on a body, with households of at least 1. Statuses and occupations are at least one, each declared and given once.

Then each standing gained by foundation is one that some template's package begins with.

Loading checks the private building rule after the foundation templates, in the order of its fields, and reports the first failure, naming the field:

- Its months and years: each at least 1.
- Who builds: households or actors, or both. Each class is declared and given once, and some ladder of wants of the class or of one of its grades has a rung toward an asset of the kind `building`. Each kind of actor is declared and given once, and some fund of the kind has a building step for a kind of work the rule starts.
- Its kinds of loan: each declared and given once.
- Its sites: at least one, each given once.
- Its own homes: classes at least one, each declared and given once, some ladder of the class or of one of its grades both putting money toward an asset of the kind `house` or `building` and having a step of dwelling that is the whole of a building type started by `own-home`; a price rule of the kind `area` in `holdings.json`; months of at least 1; sites at least one, each given once; for `replace`, a tenure of parcels or dwellings whose holders may sell under some value; and sitting tenants only where `replace` is among them.
- Its surplus: a share from 1 to 1000 and months of at least 1; responses at least one, each given once, with shares of at least 1 coming to at most 1000. A `decay` response requires at least one building type divided into dwellings with yearly upkeep.
- Its new establishments: a distance of at least 1.

Then each kind of work started by `private` needs the rule, is a building type with at least one dwelling share, since the payback test reads rent from dwellings, and needs a due that charges rent by dwelling; and the rule, where declared, starts some such kind. Each kind started by `own-home` needs the rule to have `own_homes`; is a building type whose dwelling shares include the first declared, the whole of a building; and is sought whole at a step of some ladder of one of the listed classes that puts money toward a home.

Loading checks the water networks' rules after the private building rule, in the order of their fields, and reports the first failure, naming the field:

- Each kind of water: a channel's losses are each from 1 to 1000 and come to at most 1000, its posts are at least 1 and its occupation is declared, and a navigable channel's kind of leg is declared and on water, with a flow of at least 1; and a facility outlet's good is a declared flow good.
- The allotment by priority: its classes at least one, each given once, and every class some kind of outlet is of among them.
- Grants: the fee a declared due with no tenure, and lapses each given once.
- Fees: each a declared direct levy whose payer is the establishments of a kind, each given once, and no two on the same kind.
- Cuts: each given once.

Then each kind of work's effects on a source or a channel name a declared kind of water of that role.

Loading then checks the ground fields. Each field has at least one source. Each source names declarations of the appropriate kind, its strength is at least 1 and its season, if given, is a declared mark. Each mitigation names the relevant occupation, waste good or building rule, and its share is from 1 to 1000. The recomputation period is at least 1 if given.

Loading checks the hazards after the ground fields. Each hazard's scenario dates are valid in the calendar, its references name declarations of the appropriate kind and its numbers are within the bounds above. A work failure names a kind of work with yearly upkeep and a protection or flooding effect. If it gives remedies, the work has a keeper and the rule of default counts days and has no guarantor, pledge, eviction or service steps. An institutional fire responder names a kind of institutional household with `work`. The final reference pass checks the hazards that triggers name in `time.json`.

The water sources that `production.json` names, in the yearly factors of harvest variation, the kinds of land that depend on water and the conversions that take a share of it, are resolved against this section by the final pass described under [References between sections](#references-between-sections): each is a kind of water that is a source.

The kinds of actor that make grants at a foundation in `holdings.json` are resolved against this section by the final pass described under [References between sections](#references-between-sections): each founds with some foundation template.

The kinds of work and building types that the other sections name are resolved against this section by the final pass described under [References between sections](#references-between-sections): the hazards and kinds of work whose share destroyed or condition triggers read in `time.json`; the kinds of work on which kinds of land depend and that conversions of land need in `production.json`; the kinds of store that lie in buildings in `markets.json`, each of which some building type lists among its stores; the dwellings that classes seek in `society.json`, each of a building type divided into dwellings of the class's share; the kinds of work on which labour obligations are used, and the building types that house kinds of institutional household, in `work.json`; the kinds of work whose upkeep or building funds' charges pay for, to which a fund is restricted for a term, and which a fund's surplus rule builds, in `actors.json`; and the works at which levies take tolls, each a kind of work that stands neither on a parcel, since goods enter a building or open ground rather than pass it, nor at a point, which stands on no route, the building types by which dues charge rent, each divided into dwellings of the rate's share where the rate gives one, and the kinds of work that endowments and benefactions pay for or are restricted to, in `levies.json`. A trigger on a work's condition and a kind of land that depends on a work each require a kind of work with yearly upkeep. Where a building type is named, a kind of work of another form is refused. The standings that remittances stand for in `levies.json` are resolved against this section by the same pass, as are the kinds of settlement that the other sections name: those of marks in `time.json`, of the rates of terms of hire in `work.json`, of the intervals of survey, the scales of bands and the rates of the price rule in `holdings.json`, of the rates of dues by dwelling and the ways levies are collected in `levies.json`, and of acts of remission in `credit.json`.

## Population

`population.json` holds `vital_rates`, the schedules of births, marriages, deaths and household formation ([M60](mechanisms.md#m60-vital-rates)), optional `diseases` ([M61](mechanisms.md#m61-disease)), and optional `movement` ([M62](mechanisms.md#m62-movement-of-persons-and-households)). The same vital rates apply to individuals and to rural units' rows of people. Loading checks this section after settlements and works. The code is in `crates/tenure-core/src/ruleset/population.rs` and its submodules.

### Mortality

- `mortality` is the ruleset's life table. Each row gives the band's first `age` in completed years and annual death probabilities in `deaths.female` and `deaths.male`, in thousandths from 0 to 1000. Ages start at 0 and increase strictly. A band lasts until the next band begins, and the last band has no upper age. The ruleset gives the rates directly.
- `mortality_factors` optionally multiplies these rates. Factors are in thousandths, with 1000 for an omitted or unmatched factor. When multiple factors apply, they multiply.
    - `months` gives a `factor` for a solar `month` numbered 1 to 12, optionally in a declared weather `region` of [harvest variation](#harvest-variation). A row without a region applies in every region, and a matching regional row takes precedence.
    - `hunger` and `cold` each give the positive number of trailing `days` and the `bands` applied to the sum of that shortfall from [household consumption](mechanisms.md#m29-household-consumption). Thresholds are in thousandths of an adult-equivalent day.
    - `fields` gives `bands` of a declared ground `field` sampled `at` the `dwelling` or the facility from which the household draws `water`. Thresholds are in the field's units.
    - `statuses` gives a `factor` for each listed `status` the person holds.
    - `settlement_kinds` gives a residual `factor` for each listed `settlement_kind`.
- `childbirth` gives maternal deaths per thousand births, from 0 to 1000.
- `care` optionally lists a flow `good` and a `cause` of death. Obtaining the good reduces deaths of that cause by the `reduction`, a share in thousandths from 0 to 1000. A cause is an object whose `kind` is `baseline` for deaths under the life table and its multipliers, `childbirth` for maternal deaths, or `disease` with the identifier of a declared `disease`. Absent care gives zero reduction.

Each `bands` list of mortality factors has at least one row, with an inclusive `at_least` threshold and a `factor`. Thresholds increase strictly. Values below the first threshold take 1000. The last threshold has no upper bound. Each month allows at most one row per region and one row without a region. A field and sampling location, status, kind of settlement, or care good and cause pair is given at most once in its respective list.

### Fertility

- `bands` gives the annual probability of a birth to a married woman, in `births` in thousandths from 0 to 1000. Ages are in completed years and increase strictly from each band's first `age`. Below the first band and from the final band's age on, the probability is zero. The final band gives zero births.
- `statuses` optionally gives a `factor`, in thousandths, for each listed `status` the woman holds. Applicable factors multiply, with a factor of 1000 for an unlisted status.
- `limits` optionally gives one limit per `class`. A household below the given `rung` raises at most `children`, counting a child with the `female` or `male` weight from `weights`, in thousandths of a child. The rung must be present in each grade's own ladder and in the class ladder if any grade lacks its own ladder or some households can be ungraded.

### Marriage and household formation

- `marriage.age` gives the default mean age at first marriage in whole years, at least 1, by `female` and `male`. An optional `ages` row gives an `age` in the same form and names a declared `class`, a declared weather `region` of harvest variation, or both. A row without a class applies to every class, and a row without a region applies in every region. A matching row with both takes precedence, followed by a class-only row, then a region-only row, then the default. Each selector is given at most once.
- `marriage.never` optionally gives the shares who never marry for each listed `class`, in `heir` and `other`, in thousandths from 0 to 1000. The shares default to zero. When the shares differ, the rules of succession in `holdings.json` determine heirship.
- `marriage.service` optionally gives the positive `years` of service before marriage for those who leave home for service. Each listed `class` and `sex` pair matches a [labour budget](#labour-budget) leaving-home rule and is given once. Without a matching entry, marriage has no service prerequisite.
- `household_formation` is `new-household` for founding a household, `until-division` for joining the husband's parents until property is divided, or `heir-only` for joining them only if the husband is an heir. The latter two require rules of [succession](#succession) in `holdings.json`.

### Diseases

Each disease gives an `id` and an `occurrence` object. Epidemic chances and shares are in thousandths from 0 to 1000. Multipliers are in thousandths, with 1000 leaving the value unchanged.

- `endemic` gives one or more `seasons`, each naming a distinct calendar mark in `season`. An `exposure` of kind `field` gives a ground `field` sampled `at` the `dwelling` or its facility for drawing `water`. Its `bands` give increasing `at_least` thresholds in field units, with the yearly hazard in `factor` and zero hazard below the first band. An exposure of kind `water` gives the kind of water `source` and the yearly `hazard` for households drawing from it.
- `diet-linked` gives a `good` and the yearly `hazard` at full consumption share. The hazard scales with the good's share of consumption. Optional `harvest` gives a `crop` that yields the good or a good from which a chain of recipes makes it. Its `by` object is of kind `factor` to multiply the hazard by the crop's harvest factor, or of kind `weather` to multiply it by `factor` when the named weather `event` marks the crop. The crop must have a harvest factor and the event must cover its crop group and kind of land.
- `epidemic` gives `entry` and `course`, with optional `care_after`, `removal` and `measures`.

Endemic and diet-linked hazards give yearly chances of falling sick in millionths, from 0 to 1,000,000. The simulation spreads a yearly chance over the days of the season it applies in, or across the whole year for diet-linked hazards. Both occurrences require `case_fatality`, the share of sick people who die, from 0 to 1000 in thousandths. Vital-rates care can reduce those deaths.

#### Epidemic entry and course

`entry` gives a `yearly_chance`, one or more `gateways`, or both. Each gateway row names a distinct pair of `gateway` kind and `outside_market` and gives `person_chance` per arriving person and `goods_chance` per arriving tonne during an outside outbreak. Its `outbreaks` are of kind `scenario`, optionally with calendar `dates` in dated-day form, or `interval`, with mean `years` of at least 1. Where a yearly chance is given, optional `refugees` rows name a distinct `distribution` and a `factor` of at least 1000 that multiplies the yearly chance while refugees gather there.

`course` gives the length in `months` of at least 1 and a calendar mark `peak`. Each row of `ages` gives the first `age` in completed years and the shares of the band who fall `sick` and die (`deaths`). Ages begin at 0 and increase strictly, and deaths cannot exceed sickness. The last band has no upper age. Optional `crowding` gives a ground `field` read at the dwelling and ascending `bands` of `at_least` thresholds and multipliers (`factor`). Optional `settlement_kinds` gives a `factor` for each listed `settlement_kind`, each given once. The multipliers scale sickness and deaths and default to 1000 below the first threshold or for an unlisted kind. If `immunity` is true, people alive in the place at its last outbreak are spared. It defaults to false.

`care_after` gives the `overlord` kind of actor, the officers' kind of institutional `household`, and the `days` of presence, at least 1, required for care to reduce deaths. It requires a vital-rates care entry for the disease. Without `care_after`, care is effective immediately. `removal` gives the `share` of the sick sent to the stated kind of institutional `household`.

#### Epidemic measures

Each measure has a `when` condition on a switch. Each value it names must be set by a trigger for the same disease with the `outbreak` end. The trigger may watch the jurisdiction or behind a gateway. The `payer` names the paying `actor_kind` and its `fund`, with an optional positive fixed `amount` in the money of account. An optional `effect` gives multipliers from 0 to 1000 on `entry`, `sickness` (including deaths) or `length`. Omitted multipliers are 1000.

The measure's `action` is one of:

- `close-gateway` closes the named kind of `gateway` to persons and goods from the `outside_market`.
- `delay-gateway` delays the same arrivals by `days` of at least 1.
- `seal-settlement` seals the settlement and suspends its markets.
- `take-building` takes a building of the named `building_type` to house the sick for `days` of at least 1, with optional positive `rent` to its holder for the term.
- `stop-district-movement` stops movement between districts.
- `flight` gives one or more distinct `classes`, the `share` of their households who flee, and the term in `days` of at least 1.
- `send-household` gives the `overlord` kind of actor, the kind of institutional `household` sent, the `travel_days` until it arrives, and the share of remaining outbreak length removed on arrival (`shortening`).

Loading checks diseases against calendar marks and switches in `time.json`, goods in `goods.json`, harvest variation and crops in `production.json`, gateways and outside markets in `markets.json`, classes in `society.json`, institutional households in `work.json`, actors and funds in `actors.json`, distributions in `levies.json`, and ground fields, kinds of water, settlement kinds and building types in `settlements.json`. The final pass resolves the disease named by each outbreak trigger in `time.json`.

### Movement

`movement` gives one rule for each kind of movement in use. Shares are in thousandths from 0 to 1000. For a rule written as an empty object, the declarations that invoke it supply the parameters.

- `pull` gives a monthly `base_rate` as a share of the people of each rural unit. The unsigned weights `wage_gap`, `open_places`, `land_shortage` and `food_shortage`, in thousandths, scale the influence of the difference between town day wages and rural income per head, open places on the listed [distributions](#distributions), and the unit's shortages of land and food. Pull scales inversely with the route's travel time. It draws people whose [statuses](#statuses) let them leave, and at most the `unfree_share` of the rest. Optional `singles` gives the `share` moving singly into service, the distinct terms of `hire` with keep in preference order, and the annual `marriage_return` share who go home to marry. The remaining people move in whole households. Optional `gateways` gives the arrivals from outside for each distinct kind of `gateway`, in thousandths of a person per month, as exactly one of `rate`, a fixed number whatever the settlement's size, and `per_thousand_residents`, a number for each thousand residents of the settlement at the start of the month. Either is for the kind as a whole, however many gateways of it the settlement has, and a settlement with gateways of several of the kinds draws the arrivals of each.
- `arrival` applies after `days` of at least 1 without finding a dwelling or a post. The shares `join`, `turn_away` and `send_home` total 1000. The households that join take the named `idle_class`, which has an idle test for households with no occupation or holdings.
- `moving_house` moves households to homes that suit them. A step of dwelling other than the present home's counts once a household's money has reached it for `reached_months`, at least 1. Each month the `share` of the households whose homes do not suit them, from 1 to 1000, begin to look, among those that last moved at least `settled_months` ago, at least 1, or have not moved since the run began. A household without a home looks at once. Districts where its class tends to live, by the [people priors](#people-priors), come first. Absent, only a household without a home looks for one. It needs a rent for each step of dwelling on a [ladder of wants](#ladders-of-wants), since homes are compared by their rents: a [due](#dues) of the kind `dwelling` under a tenure open to households, by the night for a [dwelling share](#dwelling-shares) let by the night and otherwise not. A private building rule with `own_homes` requires `moving_house`, since a household builds a home only after it has looked for one.
- `leaving_in_deficit` completes the `leave` step of [recourse](#recourse). It is required if any class has a list with a `leave` step or follows the default sequence of arrears and leaving because it has no list. The `destination` is `origin`, `rural-unit` under the rule of movement between rural units, or `outside`. The `money` and `goods` shares give what the household carries from its money and movable goods. The `return_share` gives the share returning after the cause passes, within `return_years` of at least 1.
- `refugees` gives the `share` of a rural unit's households that flee to the nearest settlement with one of the named `distributions` open. Give `harvest_below`, a threshold from 1 to 1000 in thousandths of the unit's assessed yield, one or more `floods` naming flood hazards, or both. The harvest threshold requires an assessment by yield. The outcomes `go_home`, `settle` and `die`, plus the optional `enlist.share`, total 1000. `enlist.household` names the kind of institutional household that takes those enlisted.
- `flight` enables the flight action of an [epidemic measure](#epidemic-measures), which gives its classes, share and days away. An epidemic's refugee risk can name any distribution from the `refugees` rule.
- `displacement` sends households displaced by a hazard, demolition or eviction to seek a dwelling under their class's rules. Households that fail to find a dwelling use `arrival`. A building rule that lists a change of plot of kind `demolition` with `allowed` set to true requires `displacement`, and so do `own_homes` that may clear a building with sitting tenants ([Private building](#private-building)). Pull also requires the arrival rule.
- `between_rural_units` gives the maximum `distance` in metres, at least 1, a household searches from its unit when it leaves or forms without land. Each named tenure in `tenures` admits households, either through its holder kinds or by leaving `holders` empty, and has a regrant rule that opens land to takers or lets it to whoever pays the dues. The `due_weight` gives the weight in thousandths of the due asked in selecting among the available holdings.
- `attached` moves households with the actor, office or institutional household to which they are attached. The standing's removal rule, the office's appointment from outside and its term, or the institutional household's presence schedule supply the occasion. An epidemic measure that sends an institutional household also uses this rule.
- `directed` applies to foundation quotas, movements dated by a scenario and captives taken or brought back by a campaign. The foundation, scenario or campaign supplies the parties and terms. A foundation's open offer uses `pull`, with the foundation package contributing to the attraction.

Named distributions, floods and tenures are distinct within each list. Loading resolves them against `levies.json`, `settlements.json` and `holdings.json`. It also checks gateway kinds in `markets.json`, the idle class in `society.json`, terms of hire and institutional households in `work.json`, and the yield survey in `holdings.json`. Movement transfers the people and the goods and money they carry. Transfers across the outside boundary use the outside world's account.

## Generation and findings

`generation.json` holds the `priors` table ([M63](mechanisms.md#m63-prior)), which supplies typical ranges for generation and plausibility checks, and the named `quarters` that it and society can refer to. It also holds `thresholds` and `reference_ranges` ([M64](mechanisms.md#m64-threshold-and-reference-range)). All four lists are optional. Loading checks this section after population. The code is in `crates/tenure-core/src/ruleset/generation.rs` and its submodules.

Each quarter has an `id`. A standalone quarter gives only its `id`. A quarter of a [foundation](#foundations) template also gives its `foundation` and the `status` of one of the template's lot quarters. Give both fields or omit both. Each foundation and status pair is given once. The template supplies the lot area for its quarter.

Every parameter range is an object with inclusive `least` and `most` bounds, each a [number](#numbers) with an unsigned whole value and optional note. The least is at most the most. Shares are in thousandths from 0 to 1000. Share ranges describe individual categories and may cover only some of the categories. A list indexed by a named kind gives each `id` once. Unless otherwise specified, these lists give a `range` for each `id`.

Each row has a `settlement_kind` from the [kinds of settlement](#kinds-of-settlement) and may have a `location`. The following optional fields of `location` all apply together. An omitted field leaves that property unrestricted. The same selector can appear only once, comparing numeric bounds by value. Rows may describe overlapping areas.

- `street_rank` names a [street rank](#street-ranks). `frontage` is true for locations fronting the street and false for locations that do not.
- `market_distance` and `centre_distance` give ranges in metres to the nearest market and to the settlement centre, respectively.
- `enclosure` gives a `work` with the `enclosure` effect and an `inside` boolean, true for the inside of that work and false for the outside.
- `quarter` names a standalone or foundation quarter in `quarters`.

Each row may give a `plan`, `per_thousand_residents`, `people` and `country`. Within these objects, an omitted parameter supplies no range.

### Plan priors

- `people_per_hectare` gives the density. `land_use` gives shares of area by [land kind](#land-use) and `land_by_status` gives shares of area by [status](#statuses) of holder.
- `block_area` is in square metres. `plot_frontage`, `plot_depth` and `street_widths` are in decimetres. Each street width names the rank it measures. These dimensions and areas start at 1.
- `buildings` gives a `share` for each named [building type](#kinds-of-work). A type may give `storeys` within the type's allowed bounds and shares by material in `roofs` and `walls`. It may also give `dwellings`, the shares of dwellings by [dwelling share](#dwelling-shares). The materials and dwelling shares must be allowed by the type.
- `households_per_building` gives the number of households in a building.

### Priors per thousand residents

- `establishments` and `institutional_households` name a [kind of establishment](#kinds-of-establishment) or a [kind of institutional household](#kinds-of-institutional-household), respectively. Each gives a `count` per thousand residents and a `size` of at least 1, measured in workers for an establishment or members for an institutional household.
- `facilities` names [kinds of work](#kinds-of-work). Give `count` per thousand residents, `spacing` in metres between facilities (at least 1), or both. For example, a well for about 200 to 400 people corresponds to about 3 to 5 wells per thousand.
- `actors` gives counts by [kind of actor](#corporate-actors).

### People priors

- `statuses` gives shares of residents within each status dimension. `classes` gives shares of households by [class](#classes). A row scoped to a location gives the shares typical there.
- `occupations` gives how the heads of a class's households divide among [occupations](#occupations). Each entry has the `id` of a [class](#classes) and its `shares`, a list with the `id` of an occupation and its `share`, a single number in thousandths rather than a range. The shares are of all the heads of the class, whether or not they run an establishment, and come to 1000. The ruleset says nothing of the occupations of a class without an entry, nor, where the list is absent, of those of any class.
- `household_size` gives people per household, at least 1.
- `tenures` gives a `share` for each distinct pair of `tenure` and `object`. The object must be one of those the [tenure](#tenures) admits.
- `dwelling_holdings` gives the shares of dwellings that are `owner_occupied`, `privately_let` and `institutionally_held`. `land_in_hand` gives the share of a superior's land in hand.

Loading checks each class's entry in `occupations` in this order. The class is declared. Then, for each occupation:

- It is declared.
- A test of the class admits it. A test does if it names the occupation, or if it names no occupations and is not `idle`. A class taken by birth admits every occupation.
- It is not enough to put a household in an earlier class, unless the class is taken by birth. It is enough where an earlier class sits within no statuses and has a test that names the occupation and has no other condition.
- Some head of the class may follow it. In each dimension of status, there is a status that leaves the occupation open, among those that the test names, or if it names none, those that the class sits within, or if there are none, any.
- A labour group that may follow it has adults, the persons old enough for one of the groups that do the greatest `share` of an adult's work.
- Its share is at least 1.

Last, the shares come to 1000. Neither the shares of `establishments` in the same row nor whether the occupation has a [term of hire](#terms-of-hire) is checked.

Where a class tends to live follows from the shares of `classes`, for each district and for the kind of settlement. The midpoint of a range is half the sum of its `least` and its `most`.

- The class's share in the settlement is the midpoint in the row without a location. Where that row gives the class no share, the class may live anywhere.
- The class's share on a lot is the midpoint in the rows with a location that applies to the lot and that give the class a share, averaged where there are several. A lot that no such row applies to has the class's share in the settlement.
- The class's share in a district is the average over its lots, weighted by their area.

A class tends to live in the districts where its share is above its share in the settlement. Where there are none, it may live anywhere.

### Country priors

- `people_per_square_kilometre` gives rural density. `households_per_village` gives the number of households in a village, at least 1.
- `land_per_household` gives square metres per household by land kind.
- `field_aspect` gives the longer side of a typical field as a percentage of the shorter side, at least 100.
- `animals_per_thousand_households` gives head of animal per thousand households by [kind of herd](#herds), so it can represent fractions of an animal per household.

### Thresholds and reference ranges

A threshold reports a finding when a run's metric falls outside its bounds. A reference range gives the bounds expected for a city or region in a ruleset test. Both give a `metric`, `bounds`, a finding `severity` of `warning` or `error`, and `years`, the number of years over which to measure the metric, at least one. A reference range also gives the `place` and `source` as non-empty text. The source cites the basis for the bounds.

Give `least`, `most` or both in `bounds`. Each is an inclusive [number](#numbers) in the metric's units. When both are present, `least` is at most `most`. Fiscal balance, the town's excess death rate, natural increase and net migration allow negative bounds. All other bounds are non-negative.

The simulation publishes the following metrics. The metric object gives its `kind` and the fields listed for that kind.

- `consumption-per-head` names a `good` and measures annual consumption per person in the good's quantity units.
- `staple-wage-share` names a `good` with a reference price that appears as the `good` in at least one class's `staple` in `society.json`. It measures the cost of its ration as a share of a wage, in thousandths.
- `price-against-reference` names a `good` with a reference price and measures the price as a multiple of that reference, in thousandths.
- `stock-days` names a `good` that can be stocked, excluding all flow goods, and measures its stock in days of supply.
- `outside-trade-dependence` names a `good` that carriers can take and measures the share of its supply brought in by outside trade, from 0 to 1000.
- `fiscal-balance` measures annual receipts from the outside world less payments to the outside world, in base units of money. `arrears` counts obligations in arrears.
- `households-at-recourse-step` counts households of the named `class` at the named `step` of its recourse. The step is written by kind, as on the class's recourse list.
- `land-share` measures the share held by the named `class`, from 0 to 1000. An optional `land_kind` restricts the share to that kind of land.
- `density` measures residents per hectare of the settlement or region.
- `deaths-by-age` counts deaths in a year at the given `age` in completed years. `deaths-by-cause` counts deaths in a year from a `cause` written as for care in vital rates.
- `life-expectancy` measures life expectancy at birth in years.
- `town-excess-death-rate` measures the town death rate less the country death rate. `natural-increase` measures births less deaths and `net-migration` measures arrivals less departures. All three are per thousand residents per year.
- `water-delivered-per-head` measures litres delivered per person per day.
- `ground-field-exposure` names a ground `field` and measures mean exposure per resident in the field's units.
- `buildings-burnt` counts buildings burnt in a year.
- `works-impaired`, `works-failed` and `works-unfinished` count works of the named kind of `work` in each condition.

The balance tier computes its bounds from capacities, revenues, obligations and other figures declared by the mechanisms.
