# Snapshots

A snapshot is a run written down so that it can be read back and gone on with ([Design](../Design.md), "The run state"). It holds the ruleset, the run's own version of the place and the [run state](run-state.md), so loading it needs no other file. This document specifies the bytes, what is and is not saved, what loading checks, and which versions a build of the game loads.

A run that is saved and loaded goes on, on the same build and under the same commands, exactly as if it had not been: its [digest](run-state.md#the-digest) is the same on every later day.

The simulation writes a snapshot as [two streams](#two-streams) of bytes, which the host joins, and reads it from one. The host does the rest: it compresses the bytes with zstd, puts them in a file, and begins a new segment of [the journal](commands.md#replaying-the-journal).

## When a snapshot is taken

A snapshot is taken between days, when no command is queued. The host [applies the queue first](commands.md#saving-and-comparing), and saving while commands are queued stops the program, as taking a digest does. The events of every day that has begun have then been taken, so only those to come are saved.

### Two streams

The place is written once in each snapshot. Only commands change it, and the version that the writer holds does not change under the writer, so a worker thread can write it while the run goes on. The run state changes with every step, so it is written before the next one. In the file the place comes first, so that the tables can be checked against it as they are read.

The simulation therefore gives a snapshot as two streams, neither of which waits for the other:

- the first has the start of the file, the header, the ruleset and the place;
- the second has the tables.

The host may write both at once, the first to the new file and the second to a temporary one, each as zstd frames of its own. When both are done it adds the second to the first, then the end of the file, which the simulation makes from the hashes of both, and deletes the temporary file. Frames of zstd that follow one another are read as one stream. A host that has no use for a second thread writes the one after the other into one file.

Each stream takes memory for one block, beside what the compression needs, and the first also takes the text of the place, which is held whole while it is written. That is about 80 MB at the [ceiling](../Design.md#scale-and-budgets), and up to about twice as much while it is made. While the worker writes, it keeps the version of the place that it began with, of which an edit copies only the blocks that it changes. Until the temporary file is deleted, the disk holds the compressed tables twice.

## The file

The start of the file is the same in every format, so that any build can say which version of the game wrote a file. Every number is an integer, least significant byte first, and signed ones are in two's complement. A name is one byte with its length, from 1 to 255, and then so many bytes of ASCII.

The file is, in this order:

- 8 bytes that say what it is: `TENURE`, `0x1A` and `0x0A`;
- the number of the file format, in 4 bytes, which is 9;
- the version of the game that wrote the file, as a name. It is for messages, and nothing depends on it;
- the sections, in the order below;
- the end.

A section has:

- its name;
- its version, in 4 bytes, which is 3 for `header` and `jobs`, 2 for `identifiers`, `accounts` and `herds`, and 1 for every other section below;
- its body, cut into blocks. A block is its length in 4 bytes, and so many bytes. Every block has 65,536 bytes but the last, which has from 1 to 65,536. A length of 0 then ends the body, and is all there is of an empty one. The writer therefore need not know how long a section will be, and the reader never makes room for more than it has been sent;
- its hash: 32 bytes, the BLAKE3 hash of every byte of the section before it, from the length of its name to the 0 that ends its body.

The end is a section named `end`. Its body is the BLAKE3 hash of the bytes before the first section, and then the hash of each section before the end, in order. Nothing follows its own hash. A file that is cut off lacks the end, and one with a section lost, added, changed or moved does not match it.

The hashes find damage. They are no protection against a file that somebody has made on purpose, which is what the [checks](#loading) are for.

### The header

The first section is `header`. Its body is:

- the seed of the run, in 8 bytes;
- the hash of the document that the run started from, in 32 bytes;
- the hash of the ruleset that it started from, in 32 bytes;
- the date of day 0, as [a number of days from 1 January 1970](simulation-step.md#days), in 8 bytes, signed;
- the next day, in 4 bytes;
- the [kind of settlement](run-state.md#filling-a-run) that the city is, in 4 bytes: its position in the ruleset's list plus one, or 0 if the run has none;
- the [latitude](run-state.md#filling-a-run) of the city, in 2 bytes, signed: its tenths of a degree, or 32,767 if the run has none.

A run holds its seed and both hashes from its start, and a loaded run has those of its file.

The hash of a document or a ruleset is the BLAKE3 hash of its files as a body [below](#the-ruleset-and-the-place) holds them, without the lengths of the blocks. The document's are in their [canonical form](document.md#the-canonical-form), so a change to the layout of a file that means nothing leaves the hash as it was.

A host that lists saved runs needs to read no further than the header.

### The ruleset and the place

The second section is `ruleset` and the third is `place`. Each body is a set of files:

- the number of files, in 4 bytes;
- each file, in the order of the bytes of their paths: the length of its path in 2 bytes, the path in UTF-8, the length of its contents in 8 bytes, and its contents.

The files of the ruleset are those of a [ruleset directory](ruleset.md), all of them. Some parts are not used by the simulation, such as the priors for generating cities, and are saved with the rest. A ruleset is small, and the saved one is then read and checked as any other is. The files are written from the ruleset as loaded: an object's keys are in the order of the format, and there is no whitespace outside strings. A key that the format allows to be absent is left out if the ruleset leaves it out, and also if the ruleset as loaded does not tell the value given from an absent key, as with an empty list. Every other key is written, with the value that the ruleset gives. Where a value has a short form and a long one, such as `650` and `{"value":650}`, the short form is written unless the long one holds something that the short one cannot, such as a note, or the number of units that a price is for. Strings and numbers are written as in the document's [canonical form](document.md#the-canonical-form).

The body of `ruleset` has at most 4,194,304 bytes without the lengths of its blocks, which is about ten times what the reference rulesets take. Saving a run with a larger one is an error.

The files of the place are the layer files of a [city document](document.md#files), in their canonical form and with every edit applied. [Edits](edits.md#a-refused-list) never leave a place that would not load, so a place can always be saved. The text of all its files is made before any is written.

Both are text, and not tables like the run state's, because each already has a format that is specified, checked on loading, and able to take new fields.

### Tables

The remaining sections are the tables of the run state. A body is:

- the number of rows, in 4 bytes;
- the number of columns, in 2 bytes;
- each column: its name, the number of bytes in a value, in 1 byte, and then the value of each row. The columns are in the order in which they are listed below.

One column is written after another, so the writer needs room for a block and not for a table.

In the lists below, the number after a column is that of its bytes. A column has the name that it has in the [digest](run-state.md#the-digest), and 0 is the default of every column:

- A reference to a row of the run is its 64-bit identifier. An identifier says of which kind its row is.
- A reference to a feature of the place is one more than the feature's position among those of its layer, in the order of their identifiers. The place is in the same file, so the position cannot come to mean another feature.
- A position in one of the ruleset's lists is one more than the position, for the same reason.
- 0 stands for no reference and no position.

The sections, in order, are:

- `identifiers`, one row for each [kind](run-state.md#identifiers), in the order of their numbers: `kind` 1, and `given` 8, which is how many identifiers it has given. In the digest these are the columns named `identifiers-given`.
- `households`: `households.id` 8, `households.class` 2, `households.grade` 2, `households.institution` 2.
- `dwellings`: `dwellings.id` 8, `dwellings.feature` 4, `dwellings.household` 8.
- `people`: `people.id` 8, `people.household` 8, `people.born` 4, signed, `people.sex` 1, `people.relation` 1, `people.statuses` 6, one byte for each dimension, `people.occupation` 2, `people.kept-by` 2. A status is its position itself, with no one added. Sex and relation are the numbers that the digest has.
- `actors`: `actors.id` 8, `actors.feature` 4, `actors.kind` 2.
- `funds`: `funds.id` 8, `funds.actor` 8, `funds.position` 2.
- `holdings`: `holdings.id` 8, `holdings.feature` 4, `holdings.parcel` 4, `holdings.dwelling` 8, `holdings.rural-unit` 4, `holdings.tenure` 2, `holdings.superior` 8, `holdings.holder` 8. The rural unit is a feature of the place, and the dwelling a row of the run.
- `establishments`: `establishments.id` 8, `establishments.feature` 4, `establishments.kind` 2, `establishments.structure` 4, `establishments.parcel` 4, `establishments.operator` 8.
- `jobs`: `jobs.person` 8, `jobs.establishment` 8, `jobs.post` 2, `jobs.term` 2, `jobs.minutes` 2, `jobs.called` 4, which is one more than the day on which the person was last called, or 0.
- `rural-units`: `rural-units.id` 8, `rural-units.feature` 4.
- `rural-land`: `unit` 8, `kind` 2, `area` 8. In the digest it is the column `rural-units.land`.
- `rural-households`: `unit` 8, `class` 2, `number` 4. In the digest it is `rural-units.households`.
- `rural-people`, one row for each band of age that has anybody in it: `unit` 8, `statuses` 6, `bond` 2, `band` 1, `female` 4, `male` 4. A band is its position itself. In the digest it is `rural-units.people`.
- `land`, the holdings of land: `land.id` 8, `land.unit` 8, `land.kind` 2, `land.tenure` 2, `land.superior` 8, `land.holder` 8, `land.class` 2, `land.number` 4, `land.area` 4.
- `accounts`: `accounts.owner` 8, `accounts.money` 8, signed.
- `stocks`: `owner` 8, `good` 2, `quantity` 8, signed. In the digest it is `accounts.stock`.
- `fixed-accounts`, one row for each balance other than 0: `account` 2, `asset` 2, `balance` 8, signed. The numbers of the accounts and the assets are those of [the accounts' digest](accounts.md#the-digest), which has it as `accounts.fixed`.
- `totals`, one row for each entry of the current period with anything paid or received: `category` 2, `account` 2, `asset` 2, `paid` 8, `received` 8, both signed. In the digest they are `accounts.paid` and `accounts.received`.
- `events`: `day` 4, and `event` 8, which is the kind and the subject [in one number](simulation-step.md#the-digest). In the digest it is `events.day`.
- `travel`, always one row: `travel.west` 4, `travel.south` 4, `travel.east` 4, `travel.north` 4, all signed, and `travel.current` 1. They are [the bounds of the city, and whether the travel tables are those of its streets](run-state.md#travel).
- `travel-networks`, one row for each network that has a grouping: `travel-networks.network` 1, `travel-networks.grouping` 1, `travel-networks.side` 4. The numbers are those of the digest.
- `facility-uses`, one row for each kind of [facility](travel.md#what-is-kept) and household that uses one of the kind: `household` 8, `kind` 1, `facility-uses.water` 4, `facility-uses.structure` 4, `facility-uses.metres` 2. The kind is its number itself. The facility is a water feature or a building of the place, and is a well of the household's own if it is neither. The distance is in metres itself, so 0 is a distance.
- `outside-routes`, the [ways to the outside markets](run-state.md#filling-a-run): `gateway` 4, `market` 2, `inward` 2 and `outward` 2, which are kinds of leg, and `metres` 4. The digest does not have it.
- `herds`, one row for each [herd](run-state.md#herds-of-a-rural-unit) for which labour has been done since it last yielded: `worker` 8, `unit` 8, `herd` 2, `herds.minutes` 8. The worker is whoever keeps the herd, which is the unit itself.
- `work`, one row for each [batch in hand](run-state.md#batches-in-hand): `work.establishment` 8, `work.recipe` 2, `work.done` 4.
- `markets`: `markets.id` 8, `markets.structure` 4, `markets.form` 2.
- `market-demand`, one row for each good that was [sought at a market](run-state.md#what-was-sought): `market-demand.market` 8, `market-demand.good` 2, and `market-demand.week` 8 and `market-demand.week-1` to `market-demand.week-4`, 8 each, all signed.
- `debts`, one row for each [debt](run-state.md#debts): `debts.debtor` 8, `debts.creditor` 8, `debts.cause` 1, `debts.instance` 2, `debts.asset` 2, `debts.due` 4, and `debts.amount` 8, signed. A debtor or a creditor of 0 is the outside world. The cause is its number itself, the instance is a position in the list that the cause has, and the asset is numbered as in `totals`.

A table with no rows is written too.

## The order of rows

The rows of a table are in the order of their identifiers. Those without identifiers of their own are in the order of the columns that tell them apart, taken from the left: the ways to the outside markets by gateway and then market, the stocks by owner and then good, the events by day and then event, the networks by number, the facilities in use by household and then kind, the herds by worker, unit and herd, the batches in hand by establishment and then recipe, what was sought by market and then good, the debts by the columns before the amount, and the people of a rural unit by unit, statuses, bond and band. Statuses are compared byte by byte, the first dimension first. These columns are the key of the table, as the identifier is of the others. A job is in the order of its person.

People are the exception. They are in the order of their households, and within one the head comes first and the others follow by identifier.

So the file says nothing of slots, or of where a row is in its group. Nothing in a result depends on either, but for the head's place ([Tables](run-state.md#tables)). A rule that chose by them would break that, and a run that had been loaded would then go another way than one that had not, which is what the tests of saving look for. For the same reason the order is not state, and the digest does not cover it. The same state always gives the same bytes.

## What is not saved

These are made again on loading, from what is saved:

- the handles, the slots, and the free slots and blocks;
- the indexes by identifier, where each person lives and works, and the home of each household, which its dwelling gives;
- the groups, from the column that names the owner;
- the list of each actor's funds, in the order of their identifiers;
- the bands with nobody in them, of people of a rural unit who have somebody in another. People of some statuses and bond with nobody in any band are not kept, so no system may give a meaning to there being such a row;
- the land that the people of each rural unit work, and the masters of its people under a bond, which follow from the holdings;
- the [height grid](terrain.md), which is baked from the place, on the plane that follows from the bounds;
- the [travel tables](travel.md#snapshots), which are made again from the place and the groupings, with the facilities nearest to each street node;
- the lists of the [facilities](travel.md#what-is-a-facility) of each kind, which are read from the place.

The tickets of commands are not part of the run state, so a loaded run [counts them from 0](commands.md).

[Travel](travel.md#snapshots) lists what the rest of the travel state will add.

## Loading

Loading gives a run or an error, and never part of a run. A file may be damaged, or made by anybody, so no file stops the program or makes it take memory out of proportion to the file:

- The host gives the most bytes that it will read, after decompression. A longer file is refused when it passes them.
- Room is made as bytes arrive, and never for a number of rows or a length because the file states it. The first column of every table is part of its key and is never missing, so once it has been read, that many rows have been received, and only then is room made for a column that takes its default.
- The height grid takes room for the whole plane, however few the features on it. It has at most 4,096 cells on a side, so it takes at most 67 MB. The bounds are checked before it is baked.
- Checking the place and the tables takes time in proportion to their size, or to sorting them. So the loader of rural units finds statuses and a bond given twice by sorting the unit's people, not by comparing each with every other. Some checks of a ruleset compare each entry of a list with all those before it, so it is the limit on the size of the ruleset that bounds their time. Baking the height grid from the terrain has [a limit of its own](terrain.md#cost).
- The people of a rural unit take room for every [band of age](run-state.md#people-of-a-rural-unit) of the ruleset, and the file has only the bands with somebody in them. The number of different unit, statuses and bond, times the number of bands, is at most 33,554,432, which is checked before the room is made.
- The table of the facilities that households use has 4 bytes for each household and kind of facility and 8 more for each household, and the file has only those in use. A kind provides a good, of which a ruleset has at most 100, so the table takes at most 408 bytes for each household in the file.
- The first error is reported, with the section, and with the column and the row if it has them. An error in a value may be reported before the hash of its section is reached.

The sections are read in order, and each is checked against those before it. The ruleset is loaded, and then the place, with every check that loading either from a directory makes. A run then checks what its own code relies on:

- The date of day 0 is from −2⁴⁰ to 2⁴⁰, both included. That holds the days of every year that a run can start in, and the date of any day of the run fits in 8 bytes. The next day is from 0 to 2³¹, both included, the last being that of a run whose [last day](simulation-step.md#days) is over.
- A table has at most 2²⁸ rows, or 268,435,456. This is checked on the number that it states, before any column is read, and is what keeps the slots of its rows within 32 bits. How many rows are read is otherwise limited only by the bytes received.
- The columns are those of the section's version, in their order and with as many bytes to a value as it says. No section comes twice.
- The paths of a set of files are in strictly ascending order. Nothing is left in a body after its last column or file.
- Every identifier is of the kind of its table. Its count is from 1 to the number that the kind has given, which is at most 2⁴⁷. A kind [can give](run-state.md#identifiers) 2⁴⁸ − 1, so a loaded run has at least 2⁴⁷ − 1 of each kind still to give, and no file can make one that soon runs out. No real run comes near 2⁴⁷, so only a run loaded from a file made on purpose can go past it. Saving such a run is an error, so a file that would not load is never written.
- The rows are in [their order](#the-order-of-rows), and no two have the same identifier or, where rows have none, are told apart by nothing.
- Every reference is to a row or a feature that is there, of a kind that the column may name, and every position is in its list. A reference that a row cannot be without is not 0.
- Sex is 0 or 1, and relation from 0 to 4. A band is one of the ruleset's, which has at most 128 if any rural unit has people. A category, an account and an asset have the numbers of [the accounts' digest](accounts.md#the-digest), and the account of a fixed balance is a fixed one.
- What is paid and received in the totals is not below zero. A row that is written only for something other than 0 has it.
- Of columns that exclude one another, such as the parcel, the dwelling and the rural unit of a holding, one is given, or at most one where there may be none.
- Every household with people has one head. No household has two homes, and nobody has two jobs.
- No actor has two funds with the same position.
- A way to an outside market is at least 1 metre long.
- The term of a job is a term of hire and not a bond, though its position is in the list of both.
- A [post](ruleset.md#kinds-of-establishment) has no more jobs than its `count` if its number is fixed, or than its `most` if the number goes by output and has one. The number that the output gives is not checked, since it can fall while people have the jobs. The minutes of a job are no more than the 1,440 of a day, and the day on which its person was last called has begun.
- A batch in hand is of a recipe that an establishment of the kind works for itself. A `work.done` of 0, or of 1,000,000 or more, is refused.
- Nobody owes a debt to themselves, the outside world included, and nobody owes a flow good. The cause of a debt is one that there is. The instance of a wage is a term of hire and not a bond. A wage is owed by a holder to a household. The amount is above zero.
- No holding, and no holding of land, is its own superior. Several may be held of one another in a circle, since a document may have them so and a run keeps them, so none is looked for.
- The herds are among those that the units keep. The minutes are above 0, and no more than the herd takes in 28 days.
- The accounts pass [their check](accounts.md#the-check), so money and goods still come to nothing over all of them. Saving accounts that do not pass it is an error.
- No event is on a day that has begun or after the last that a run can have, and each is of a kind that there is, with a subject of the kind that it takes. The subject may have ended, since [an event may outlive it](simulation-step.md#events-that-no-longer-apply).
- There is one row of travel. The bounds of the city are multiples of 40, not reversed, and [have a plane](terrain.md#the-plane), and the terrain can be baked on it. Whether the tables are current is 0 or 1. If they are, the foot network has a grouping.
- A network is 1, 2 or 3, and a grouping too. The side of the cells is 0 for a zone for each node, and is otherwise from 1 to 3,355,444, in metres. That is the greatest side that [travel](travel.md#zones) tries.
- The ruleset declares the kind of every street segment, and those of its works.
- A household uses facilities of kinds that there are, and each is a facility of its kind that anyone may use, or a well of the household's own if the kind has any wells that serve only their own parcels. Whether the household lives on a parcel with one is not checked, since it keeps its facility until the kind is next given out, though it may have lost its home by then. No distance is more than 65,534 m.
- The city has no more than 65,535 facilities of a kind that [anyone may use](travel.md#what-is-kept), and the parcels that its wells stand on [can be found](travel.md#what-is-a-facility).

A feature is found by its position, and a row by its identifier, in the index that its table keeps. The people are in the order of their households and not of their identifiers, so a person given twice is found by the run's own index of where each person is, which loading fills. It is searched once for each person before they are added, and the first repeat ends the loading. The same index finds the person of each job. Every index is a B-tree, in which a search or an addition takes time in proportion to the logarithm of the number of rows, whatever order the identifiers come in, so no file can make its order slow to load.

## Versions

There are three kinds of number:

- the number of the file format, which goes up when a table is added or removed, or when the way that the file, a section or a table is laid out changes. What columns a table has does not count;
- the version of each section. It starts at 1, for a table added later too. For a table, it goes up when a column is added or removed, or changes its meaning, and for `identifiers` when a kind is added too. For `header`, it goes up when what the header holds changes. For `ruleset` and `place`, it goes up when the format of their files does so in a way that needs old files to be converted;
- the version of the game, which is only reported.

A file with a newer number than the build knows, or a section or column that it does not know, is refused. The error names the version of the game that wrote the file. A build never leaves out what it does not know, since the run would go on without it.

Which older files are loaded is this rule, and no other part of the format depends on it:

- Until the first release of the game, a build may refuse a file with an older number.
- From the first release on, every later build loads the files of that release and of every one after it.

An older file is loaded so:

- A column that was added after the version of its section has the default, 0, in every row, which [means what its absence meant](run-state.md#adding-a-column-or-a-table). A column that the section's version has and the file lacks is an error, and so is a missing column of the key, in any version.
- A table that was added after the file's format is loaded as an empty one. One that the file's format has and the file lacks is an error.
- A kind of identifier that was added after the version of `identifiers` in the file has no row there, and has given none. A row that the version has and the file lacks is an error.
- A column or a table that is no longer used is read, and turned into what replaced it.
- An older ruleset or place is converted to the present format, file by file, and then loaded as any other.

A run that is loaded by another build than the one that saved it goes on, but not always as it would have on the old one, since the rules of the simulation may have changed.

## A changed ruleset

A run goes on under the ruleset in its snapshot. If the ruleset's directory has changed since, that has no effect on the run. Loading does not compare them. The host may, by the hash in the header, to tell the user.

Going on under another ruleset takes an explicit command, which translates every position through the identifiers of what the two rulesets declare. There is no such command yet. A switch that the ruleset declares is not a change of ruleset.

## Adding a column or a table

What the digest covers, a snapshot covers. A new column or table follows the rules of [the run state](run-state.md#adding-a-column-or-a-table), and:

- it is written, read and added to the digest in the same change;
- a new column raises the version of its section, and nothing else;
- a new column is never part of the key of a table that exists;
- a new table takes a place after the others, before the end. It raises the number of the file format, and nothing else;
- the name of a column or a section is never used again for anything else.

The code names every field of a table and of the run where it writes them, so that a field which is left out is an error of the compiler. Tests compare the columns of the digest with those of the snapshot, and the digest of a run before and after it is saved and loaded. Another compares the number of the format, and the version and the columns of each section, with [a checked-in list](../../crates/tenure-sim/src/snapshot/format.txt), so that a change to what is saved shows in the list, beside the number that has to go up with it.

## Size and time

These are sizes for a city at the [ceiling](../Design.md#scale-and-budgets), before compression. The measured ones are of the first day of a made-up city of 250,256 people.

- The place takes 80 MB, measured.
- The tables of the run state are estimated at about 60 MB, from the bytes of a row and the counts of the design. The people of the rural units are 16 MB at most, stocks 13 MB if a household has 12 goods, holdings 8 MB, people 8 MB, and holdings of land 7 MB with 16 to a unit. The events are not counted.
- The tables of the made-up city take 27 MB, measured. They are lighter than the estimate because it has no holdings of land, and because its stocks take 2 MB and the people of its rural units 4 MB. Its people and its other holdings take what is estimated.
- A ruleset is about 0.3 MB.

The whole is therefore about 140 MB, more than half of it the text of the place. Text and columns of like values both compress well, but no ratio has been measured. The state of travel will add to it.

The times are for the same city and for one of 1,002,600 people, at the supported maximum, on one performance core of the [reference machine](../Design.md#scale-and-budgets). They include the hashes, but not compression or writing to a disk:

- The run waits while its place is copied, which takes under 1 ms, and its tables are written: 60 ms at the ceiling and 289 ms at the maximum. Of that, 11 ms and 53 ms are the check of the accounts.
- Writing the first stream takes 0.9 s and 3.7 s. Nearly all of it is making the text of the place.
- Loading takes 1.9 s and 9.9 s.

The budget for writing the tables, with the check of the accounts, is 150 ms at the ceiling and 600 ms at the maximum. That leaves room for the rows that the made-up city lacks.

The example `snapshot` of `tenure-sim` prints the size of each section and the time of each part.

What memory writing takes is under [Two streams](#two-streams). Loading holds the text of the place until it has been read.
