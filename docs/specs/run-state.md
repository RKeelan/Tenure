# The run state

The run state is what a simulated run changes from day to day: the people, their households, and what they hold ([Design](../Design.md), "The run state"). It is laid over the run's own version of the city, which only [commands](commands.md) change. This document specifies its tables, its identifiers, how money and goods enter it, and how two run states are compared. The code is in `crates/tenure-sim/src/`.

The run state refers to the ruleset by position: a household's class is the class's position in the ruleset's list of classes, from 0. A [saved run](snapshots.md) holds its ruleset, so a position keeps its meaning for as long as the run keeps its ruleset. The command that continues a saved run under a changed ruleset translates every position, through the text identifiers of what the two rulesets declare.

## Tables

Most kinds of row are held in the tables of `tenure_core::table`, whose rules are the design's ([Design](../Design.md), "How rows are stored"). A row has a slot of its own and a handle, and an index finds it by its identifier. Households are such a table.

Rows that belong to another row, and are read with it, are held in groups instead, in `groups.rs`. The people of a household are such a group, and so are the [stocks of a holder](accounts.md#holders).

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
- 3, a dwelling;
- 4, a corporate actor;
- 5, a fund;
- 6, a holding;
- 7, a rural unit;
- 8, a holding of land in a rural unit;
- 9, an establishment;
- 10, a market.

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
- their status in each of the ruleset's [dimensions](ruleset.md#dimensions), as the status's position among those of the dimension;
- their [occupation](ruleset.md#occupations), if they have one, as its position in the ruleset's list;
- the [bond](ruleset.md#bonds) or the [term of hire](ruleset.md#terms-of-hire) by which the household keeps them, if it keeps them by either, as its position in one list of the ruleset's bonds and then its terms of hire. The household is the master of one kept by a bond.

These take 22 bytes a person. A position in the ruleset is held in one byte, so a run takes a ruleset with at most 256 each of classes, grades in a class, kinds of institutional household, statuses in a dimension, bonds, kinds of actor, funds of one kind of actor, tenures, kinds of land, kinds of establishment and posts of one kind of establishment. One value of the byte of an occupation, and of the byte for what keeps a person, stands for none. A ruleset therefore has at most 255 occupations, and at most 255 bonds and terms of hire together.

A person's age is in full years of 365¼ days, counted from the day after the birth: they are `y` years old once `y × 1461 / 4` days, rounded down, have passed since that day. So whoever starts a run at a given age is of that age on its first day, whichever birthday they have.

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

## Actors and funds

A corporate actor, such as a lordship or a commune, has:

- its identifier;
- the [actor of the city document](upper-layers.md#actors) that it is, which gives its overlord, its seat and its jurisdiction;
- its [kind](ruleset.md#kinds-of-actor), as the kind's position in the ruleset's list;
- its funds, as a group.

A [fund](ruleset.md#funds) has:

- its identifier;
- its actor;
- which of the funds of the actor's kind it is, as its position in the kind's list.

A fund is a row of its own, since what an actor receives and pays goes through one of its funds, and each holds money and goods apart from the others, in its own [account](accounts.md#the-accounts). An actor that is seated outside the map has no funds, as the [document format](upper-layers.md#actors) says: its receipts go to the outside world's account, and what it pays for comes from there.

A run does not yet say who holds an actor's offices.

## Holdings

A holding is one object held by one holder on the terms of a [tenure](ruleset.md#tenures). It has:

- its identifier;
- the [holding of the city document](upper-layers.md#holdings) that it started as, or none if it was made in the run;
- its object: a lot, which is a parcel with its buildings, a dwelling, or the whole of a rural unit;
- its tenure, as the tenure's position in the ruleset's list;
- its superior, the holding that it is held of, if any;
- its holder, a household or an actor, or none if nobody holds it.

A dwelling without a holding of its own goes with its lot. The holder and the superior are other rows of the run, as a dwelling's household is, and are never given by a place in a list. A holding does not end with the household that holds it. The rule that ends a household says first who has its holdings, or that nobody does.

A holding takes about 75 bytes, its index included. A city at the [ceiling](../Design.md#scale-and-budgets) has about 180,000, which come to 13.5 MB of the 16 MB that the design allots to holdings, actors and funds.

The areas of land in a rural unit that the document gives as holdings are not in this table, but [with the unit](#rural-units).

## Establishments

An establishment is a workplace, such as a bakery, a mill or a tavern. It has:

- its identifier;
- the [establishment of the city document](upper-layers.md#establishments) that it started as, or none if it was opened in the run;
- its [kind](ruleset.md#kinds-of-establishment), as the kind's position in the ruleset's list;
- its premises, a building or a parcel of open ground;
- its operator, the household or the actor that runs it, or none if nobody does.

The operator is another row of the run, as the holder of a holding is. The rule that ends a household says first who has its establishments, or that nobody does. The posts of an establishment are those of its kind, and the people who fill them are its [jobs](#jobs).

An establishment takes about 72 bytes, its index included. The 20,000 of a city at the ceiling come to about 1.5 MB.

## Jobs

A job is a person's work at an establishment. It has:

- the person, who has one job at most;
- the establishment;
- the post, as its position among the [posts](ruleset.md#kinds-of-establishment) of the establishment's kind;
- the [term of hire](ruleset.md#terms-of-hire), or none if the person works there as one of the household that runs the establishment. It is a position in the same list as [what keeps a person](#people).

A job has no identifier, since its person stands for it. The jobs of an establishment are a [group](#tables), and an index finds where a person works. The person's occupation is that of the post. The positions of a post that nobody fills are its number less its jobs, or none if it has more jobs than that. It can have more if its number goes by the establishment's output, which can fall while people have the jobs. These positions are not stored.

It also has the minutes a day that the person can work there, before any stoppage, as [their household last allotted them](economy.md#hours). When a run is [filled](#hours-at-the-start), everyone with a job is allotted those of day 0. For one who is hired by the day or the piece, it has the day on which they were last [called](economy.md#who-is-called), if they have been. Somebody without a job has that day among the columns of [people](#people) once a system calls them, and takes it along on taking a job or leaving one.

Nothing matches workers to jobs once the run has started, so the jobs stay as they are at the [start](#posts-filled-by-hire).

A job takes about 40 bytes, with its place in the index and the room that its group keeps. The 60,000 of a city at the ceiling come to about 2.5 MB.

### Batches in hand

An establishment that has begun a [batch](economy.md#a-batch) and not finished it has the batch in hand. It has the inputs no longer and the outputs not yet. A batch in hand has:

- its establishment;
- its [recipe](ruleset.md#recipes), as the position in the ruleset's list, of those that an establishment of the kind works for itself;
- how much of it is done, in millionths.

A batch that is finished, or has not been begun, has no row. An establishment has one batch of a recipe in hand at most, so these two tell a batch from every other. It takes 16 bytes. In the digest it is a value of the column `work.done`, in the row of its establishment: the position of the recipe plus one, in bits 32 and up, and the millionths done below.

## Markets

A market is a place where goods are offered and bought. It has:

- its identifier;
- the building or the open ground of the city document at which it is held, which is one of its [structures](layers.md#structures);
- its [form](ruleset.md#forms-of-market), as the form's position in the ruleset's list.

The document has no markets. When a run is filled, each building or open ground of a kind that is among the [places](ruleset.md#forms-of-market) of a form is a market of that form, in the order of the identifiers of the structures. [Whose market is whose](economy.md#whose-market-is-whose) is worked out from where they are, and is not part of the state.

### What was sought

What buyers [sought](economy.md#what-a-market-has-and-is-short-of) of a good at a market has a row of its own, by the market and the good. It has the quantity in the current week of the run and that in each of the four weeks before it, none of them negative. A good that was not sought in any of these weeks has no row. A row takes 50 bytes. In the digest its row is the identifier of the market, with the position of the good in bits 53 and up.

When a run is filled, the four weeks have [the demand that is taken to have gone before it](economy.md#what-a-market-has-and-is-short-of).

## Rural units

A rural unit has:

- its identifier;
- the [rural unit of the city document](upper-layers.md#rural-units) that it is;
- its land, as a group, with one row for each [kind of land](ruleset.md#kinds-of-land) in it: the kind, as its position in the ruleset's list, and the area in square metres;
- its holdings of land, as a group;
- its households, as a group, with one row for each class that has any there: the class, as its position in the ruleset's list, and the number of households;
- its people, as a group.

A holding of land stands for several holdings alike, as one of the document does, and has:

- its identifier;
- its kind of land and its tenure, as positions in the ruleset's lists;
- its superior, if any, which is a [holding](#holdings), such as the whole of the unit, or another holding of land;
- its holder, which is a household of the city, an actor, or the unit's households of one class, as the class's position in the ruleset's list, or none if nobody holds it;
- the number of holdings that it stands for, and the area of them all in square metres.

The household that works land is the one that holds it with nothing held of it, unless people under a bond [work it](economy.md#work-on-land) for those who hold it. What a holder works of a holding is therefore its area, less the areas of the same kind of land that are held of it. Land of another kind that is held of it counts only under its own kind. If the city document puts more land of a kind in holdings than the unit has, the first in their order have theirs, up to what the unit has. Land that is in no holding goes with the whole of the unit, whose holder is that of the holding of the whole.

A holding of land does not say which holding of the document it started as, since holdings are divided and joined in a run, and several households may each have a part of one.

A row of land takes 9 bytes and a holding of land 46. A city at the ceiling has 10,000 rural units. With up to 16 kinds of land and 16 holdings in each, which is more than any unit of the reference towns has, they take 9.4 MB, with the index of the units. The households of the Roman town hold land of the fields around it in about 1.35 rows for each household, more than those of the French one. At that rate the 60,000 households of the ceiling take another 6 MB, since the rows of one unit have room for a power of two. The design allots 16 MB to the two together. At the supported maximum both are four times as large, and so is the allotment.

### People of a rural unit

The people of a rural unit are numbers, and not rows of their own as the city's are. They have no identifiers. The people who are alike in status and bond are one row, which has:

- their status in each of the ruleset's [dimensions](ruleset.md#dimensions), as a [person's](#people) is held;
- their [bond](ruleset.md#bonds), as its position in the ruleset's list, if they are [under one](upper-layers.md#rural-units) and so live in no household of the unit, or none if they live in its households;
- the number of women and girls and the number of men and boys in each band of age, as a group, with the youngest band first.

The bands of age are the ruleset's. One begins at birth, and one at each age at which one of these changes:

- the chances of dying, of having a child, and of falling sick or dying in an epidemic;
- the age at marriage, for any class or weather region, and the age at which the young leave home for service;
- the [labour group](ruleset.md#labour-groups) of a person of either sex;
- what a person eats, by the [scale](ruleset.md#household-consumption) of consumption.

So everyone of one sex in a band is in the same labour group and eats as much, and how many a unit has of each labour group follows from the bands. High Medieval France has 11 bands and Imperial Rome 10. An age that matters only to something else, such as a [levy](ruleset.md#levies-and-transfers), an exemption from one, an office or the price of a slave, begins no band. If it falls inside one, the number of people on either side of it is an estimate.

The people of the households are not divided by class. Those of a class are estimated from its share of the unit's households.

A row of households takes 5 bytes, one of people 16, and one of a band 8. A unit with households of 8 classes, and people of 4 sets of statuses and bonds in 16 bands, takes about 630 bytes, which is 6.3 MB for 10,000 units. The design allots 8 MB to them, and four times as much at the supported maximum.

### Herds of a rural unit

The people of a rural unit keep [herds](ruleset.md#herds) on the pasture that they work, as [the economy](economy.md#work-on-land) specifies. How many animals are in each follows from the land and the ruleset, and is not part of the run state. What a run keeps is the labour done for each herd since it last yielded, or since the run started, in minutes. It yields by that at the end of the day before the monthly work of whoever keeps it.

In the digest it is the column `herds.minutes`. The row is the identifier of whoever keeps the herd, that of the unit it is in, and the herd's position in the ruleset's list, mixed in that order into one word as a list is.

A herd takes 32 bytes. The 10,000 rural units of the ceiling, with three herds each, take about 1 MB of the 16 MB that the design allots to their land.

## Debts

The ledger has what the holders of [accounts](accounts.md#the-accounts) and the outside world owe one another, as [the economy](economy.md#debts) specifies. A debt has:

- its debtor and its creditor, each a household, a fund, a rural unit, an establishment or the outside world, and not the same;
- its cause, by number: 1 a wage, 2 a rent, 3 a levy, 4 outside trade, 5 carriage;
- which wage, rent, levy, outside market or mode of carriage it is, as a position in one of the ruleset's lists. For a wage it is the [term of hire](ruleset.md#terms-of-hire), as a position in the list of its bonds and then its terms of hire, as for a [job](#jobs). For a rent and for a levy it is one of the [levies](ruleset.md#levies);
- money or the good in which it is owed;
- the day on which it falls due;
- the amount left to pay, which is above zero.

A debt has no identifier, and no two are alike in all but the amount. A debt takes 56 bytes. In the digest it is the column `debts.amount`. The row is the identifiers of the debtor and the creditor, with 0 for the outside world, the number of the cause, the position plus one, the number of the money or the good in [the accounts' digest](accounts.md#the-digest), and the day, mixed in that order into one word as a list is.

A run starts with no debts.

## Filling a run

A run starts from the city document, its ruleset, the kind of settlement that the city is, its latitude, the ways to its outside markets, a year, and a seed. [The first day](#the-first-day) is a date in that year or soon after it. The document gives neither the kind of settlement, nor the latitude, nor those ways, nor the year, so whoever starts the run does. Every ordinary household is made here, since the document holds only the exceptional ones.

The run keeps the kind of settlement, on which marks and rates of pay may depend, as its position in the ruleset's list. It is not in the [digest](#the-digest), as the ruleset and the seed are not. Nor is the latitude, which the run keeps in tenths of a degree, from -900 in the south to 900 in the north. The latitude may be left out if the ruleset gives [daylight](ruleset.md#working-time) by the month.

A way to an outside market says that one of the ruleset's [outside markets](ruleset.md#outside-markets) lies behind one of the city's [gateways](upper-layers.md#gateways), by which of the ruleset's [kinds of leg](ruleset.md#kinds-of-leg) goods come in from the market and by which they go out to it, and how many metres they go, at least 1. A road is of the same kind both ways, but a river is of one kind upstream and another downstream. A market may have ways to several gateways, and a gateway may have several markets behind it, but a market has one way at most to each gateway. The whole of a way is of one kind of leg in each direction. A way of a kind that no [mode of carriage](ruleset.md#carriage) can use is accepted, and nothing is carried on it. The run keeps the ways, which are not in the digest either. A run may be given none, and the city trades with no market that has none.

A run does not start, and the error says why, if:

- the ruleset does not declare the kind of settlement, a class or a kind of institutional household that the document gives a household of the city, the kind of one of the city's actors, the tenure, the kind of owner or the class of a holding, one of an area of land included, a kind of land, the bond or the status of people of a rural unit, the occupation of a person, or the kind of an establishment or the tenure or the kind of owner of its open operator;
- the ruleset has more classes, kinds of institutional household, bonds, kinds of actor, funds of one kind of actor, tenures, kinds of land, kinds of establishment, posts of one kind of establishment, occupations or forms of market than a run has [room for](#people), more bonds and terms of hire together, or more than 65,535 recipes;
- the ruleset has more than 128 [bands of age](#people-of-a-rural-unit), or is larger than [a snapshot takes](snapshots.md#the-ruleset-and-the-place);
- the rural units have more [rows of people](#people-of-a-rural-unit), times the bands of age, than [a snapshot takes](snapshots.md#loading);
- the ruleset gives no shares of households by class for any kind of settlement;
- the ruleset gives no size of household for any kind of settlement, and the document has a rural unit in which households live;
- a rural unit has more than 4,294,967,295 households, or more people than that, counting the [households](#rural-households) that its people of a status form and the [people](#rural-people) of its households, since a run holds either number in four bytes;
- the document gives a person a status that the ruleset does not declare in its dimension, or a dimension has more than 256 statuses;
- a building of a type that is divided into dwellings has none in the document. The document format has a run [divide such a building](upper-layers.md#dwellings) to suit its households, which is not built;
- the ruleset has couples join the husband's parents on marrying, or the statuses of a dimension [drawn at birth](ruleset.md#dimensions), neither of which is built;
- the document gives a person a year of birth from which they would not be born yet on the first day of the year, or would be 110 years old or more;
- the ruleset's year is not that of the modern calendar, or the harvest of a crop that is a class's [staple](ruleset.md#classes), or that the people of a [rural unit](#rural-units-1) grow, has a date that [is not worked out](#the-first-day);
- a season or a stoppage of the town's [working time](ruleset.md#working-time), the season of a [recipe](ruleset.md#recipes) that an establishment works for itself, that of a rate of [pay](ruleset.md#terms-of-hire), the days of a [form of market](ruleset.md#forms-of-market) that has places, those on which a class has a [need](needs.md) or on which a good may not fill one, or the season in which a [herd](ruleset.md#herds) grazes, have a mark that applies to the city and whose days [are not worked out](ruleset.md#the-marks-of-a-day);
- the days on which a [term of hire](ruleset.md#terms-of-hire) is paid, those of the mark on which it ends among them if it gives no others, [are not worked out](ruleset.md#the-marks-of-a-day), or can be more than eight years apart;
- the ruleset takes [daylight](ruleset.md#working-time) from the latitude, and none is given;
- a way to an outside market names a gateway that the city does not have, a market or a kind of leg that the ruleset does not declare, or one that is not among the first 256 of the ruleset's list, or the same market has two ways to one gateway;
- the households, the funds, the rural units and the establishments would start with more money or goods than an account or a total can hold. The error names the class, the kind of institutional household, the fund, the rural unit, the kind of establishment or the money good at which they become too much. The same holds if more of a good would have been [sought](#what-was-sought) at a market in a week than an account can hold, and the error names the good.

### The first day

A run starts the day after the main grain harvest, so stocks are what the harvest gave and no grain stands in the fields. That is an assumption, since neither the document nor the ruleset gives a date.

The main harvest is that of the crop that grows the [staple](ruleset.md#classes) which the most classes work at home, and the first of those in the ruleset's order. A crop grows a grain if the grain is its seed, since it may be stored in the sheaf. A crop counts if it has no switch condition, or one that holds while each switch has its default value. The groups of crops do not say which are grain, as one of them may have hay or vegetables in it too.

The run starts the day after the first main harvest to end on or after the first day of its year. If no staple is grown, the run starts on the first day of the year.

A run does not start if the harvest has a date that the simulation [does not work out](ruleset.md#the-marks-of-a-day), such as one counted from an equinox or a solar term, or one of the lunisolar reckoning, or if the next harvest is more than 4,294,967,295 days away, which takes a hundred thousand moves to days of [cycles](ruleset.md#cycles). Nor does it if the ruleset has a declared or world year.

The ages of people are those of the first day of the year. A person whom the document gives a year of birth may therefore be up to a year older on the first day of the run than the run has them.

### Homes

Each dwelling of the document becomes a dwelling of the run, and each has one household or stands empty. The holdings say who lives in it, by the rules by which [validation](validation.md#shares-of-the-city) counts classes:

- An authored household that lives there has it as its home.
- An open holding that is not a landlord's is held by an ordinary household that lives there, of the holding's class if it has one.
- Otherwise the document does not say who lives there, as where a landlord lets it or an actor holds it.

Each ordinary authored household that has no home by these rules then takes a dwelling of the third sort if it can, in two passes over these households in the order of their identifiers:

- First, the family of an actor takes a dwelling that the actor holds: the first of a kind that its class lives in, those had by grant or with an office included, in the class's order, or if there is none, the first of any kind.
- Then each household still without a home takes the first of the dwellings that its class seeks, in the class's order. If it may be of [several classes](#classes), it takes the first that any of them seeks.

One that finds no home this way starts without one. An institutional household has a home only where a holding gives it one, since most live in buildings without dwellings.

Every other dwelling for which the document gives neither an authored household nor a class has an ordinary household if a class with a share of the settlement's households seeks a dwelling of its [building type and share](ruleset.md#classes), and stands empty if none does. A dwelling that is had only by grant or with an office is not sought, so it stands empty unless the document gives one or the other. A bed in a lodging house is filled as any other dwelling is, with one household.

A building's [band of wealth](ruleset.md#bands-of-wealth) keeps no household out of it at the start, since the band is that of the households the building starts with.

### Classes

The document gives the class of most households. Any other ordinary household takes one of these classes:

- for a dwelling, the classes that seek a dwelling of its building type and share;
- for an authored household whose head has statuses in the document that alone meet one of a class's [tests](ruleset.md#classes), such as a Roman town councillor, the first such class that is open to those statuses;
- for any other authored household, every class that is open to the statuses the document gives its head, and of them only those that seek its dwelling, if any do. A class whose every test asks for a status is not open if the document gives the head other statuses in all the dimensions of those that the tests ask for. It is an error if no class is open.

The document format has the ruleset's rule of class set the class of an authored household that the document leaves out. That rule needs an occupation, holdings and wealth, which households do not have when their classes are settled, so apart from the tests of status alone, the shares of the settlement's households by class stand in for it.

Unless the document or a status gives the class, only one with a share of the settlement's households is taken. The shares are those of the ruleset's [priors](ruleset.md#people-priors) for the whole of a settlement of the kind. If the kind has none, they are those of the first kind in the ruleset's list of priors that has them. A share given as a range counts as its midpoint, half the sum of the least and the most, and the midpoints are scaled to come to the whole.

A household with only one class to take has that one. The rest choose one after another, in an order drawn at random. Each takes the class that is then the furthest below its share, or if several are as far, the one of the highest precedence. How far below is the class's share of all the ordinary households of the run, less those that have the class already.

They then go round again in the same order. Each goes to the furthest below its share of its classes if that brings the two classes nearer to their shares, and the rounds go on until one in which no household changes. An early choice of a class that others could only take later is put right this way.

So no household alone could bring the classes nearer to their shares. A class whose homes are too few falls short, and another takes more than its share. The result gives the number of households of each class beside the number that its share comes to.

Households have no [grade](ruleset.md#classes) within their class here. A grade depends on the status, office or occupation of the head, and a run does not yet say who holds an office.

### Families

Each ordinary household starts with a head, and with the head's spouse and children, if any. Its [dependants](#dependants) are drawn separately.

The people whom the document gives an ordinary household all have their places in it. What each is to the head is their [relation](queries.md#relation-to-the-head).

- The head is the household's head. If the document gives none, one is drawn.
- Every spouse is a spouse, whatever their sex. The rest of the family is that of the first of the other sex from the head, in the order of their identifiers, or if there is none, of the first of them.
- Children, other kin and dependants are there beside the family that is drawn.

The family is drawn in this order, from the ruleset's [vital rates](ruleset.md#population) for the household's class:

- Whether the head never marries. Where the ruleset gives different shares for heirs and for others, the chance is half their sum. A head too young to have married has not either. One whose spouse or child the document gives has married.
- How long ago the couple married. This is a year or more longer than the age of any child whom the document gives. Everyone marries at the ruleset's mean age for their class and sex, so an age that the document gives one of the couple settles it, the later marriage if it gives both. If that is too late for a child, the child's age settles it instead, and the ages stay as they are given. Otherwise each number of years is as likely as it is that those of the couple whom the document gives have lived through them, or if it gives neither, that one of the two at least has.
- Which of the two is still living, and when the other died. A person whom the document gives is living, and both lived until the youngest child of a given age was born. The husband is the head if both are, and the survivor if not.
- The children. A couple may have one in each full year in which both lived, by the wife's age then, but not in a year in which a child whom the document gives was born. A couple of one sex has none. Each child is then alive or not by the life table, at the mean of the chances of living to its age and to the next, since its birthday may be any day of the year. Those who have reached the age at marriage have left home, and so has the share who leave for service at a younger age.

The chance of living is that of the ruleset's life table times its factor for the kind of settlement. The factors for the month, hunger, cold, ground fields and statuses are left out, and so are deaths in childbirth and by disease, factors on births for a status, and limits on the number of children.

A person whom the document gives without a year of birth, and whose age the couple's marriage does not settle, has an age drawn by the life table. For a child, it is below the age at marriage, and one at which the child was born while both of the couple lived. For anyone else, it is from the age at marriage on. No age that is drawn or worked out is more than 109. A birthday is as likely on any day of the year, and a year counts as 365¼ days. Their [statuses](#statuses) are settled last.

These rules also leave out some things that a ruleset cannot say, or that they treat too simply:

- Nobody remarries. So a widow or widower heads more households than one did in fact, and the result gives the number of them.
- A head marries whatever their status. So the household of a cleric, unless it is an institution, may have a spouse and children.
- A head with several spouses has births from one of them only.
- The share who never marry is one of people, and is used here as one of households. A couple makes one household of two people, and two who never marry make two, so there are fewer single heads than the share means.

### Institutional households

Only the [institutional households](upper-layers.md#households) that the document gives are made. Each has as many people as its `size`. If the document gives none, it has as many as its [kind](ruleset.md#kinds-of-institutional-household) has places, and one at least. A number of places for each thousand residents is for each thousand people that the town's ordinary households would have with the ruleset's births and as many dependants as they would keep, to the nearest one with halves up. A number for each establishment is for each of the kind in the document. A number that depends on a switch is the one for the switch's default value.

- The people whom the document gives the household are all in it, even if they are more than its size, and the result gives the number of households where they are. The others are drawn.
- The head is the one whom the document gives. If it gives none, the head is the first person drawn, or if nobody is, the first in the order of their identifiers whom it gives. Everyone else is a dependant.
- A person drawn is of a sex and an age that some labour group of the kind's members admits, or some labour group of the ruleset if the kind names none. A member of a kind that names none and admits people by a bond is instead an adult of either sex, as a [dependant](#dependants) held under a bond is. Each sex that is admitted is as likely as the other, and the age is drawn by the life table. An age that the document does not give is drawn in the same way, for the person's own sex.
- A person has the statuses that the document gives them. In another dimension, a member of a kind that admits people by a bond has the status of the first bond that it names, if that is of the dimension. Otherwise they have the default, or if the kind names statuses of the dimension without the default among them, the first that it names.

So all the monks of a kind whose members are to be clerics are clerics. In a kind that names no status for its members, only those whom the document gives as clerics are.

These rules leave some things out:

- An institutional household is there from the start, even if its kind is one that is present only at times, as a travelling court is.
- Members' families do not live with them, even if the kind says that they do.
- The ages at which a kind admits people, and the length of their stay, are not used.

### Dependants

An ordinary household keeps the [dependants](ruleset.md#classes) that the ruleset gives its class: a number of each kind, kept by a bond or a term of hire. The dependants whom the document gives it count towards them. One who holds a status held under a bond counts towards the kinds kept by a bond of that status, and any other towards the kinds that are hired.

Who a dependant is depends on how they are kept:

- One held under a bond has the bond's status, and is an adult. Women and men are equally likely.
- One who is hired under a term for which the ruleset has [the young leave home](ruleset.md#labour-budget) is of the sexes and ages of those who leave: from the age at which they do to that at which those of their class and sex marry.
- Any other who is hired is an adult whom a labour group of the term's occupation admits, of any group if it names none. The sexes that are admitted are equally likely. If the groups admit no adult, the person is of any age that they admit. The person has the status that the term gives, if it gives one.

An adult is a person old enough for one of the labour groups that do the greatest share of an adult's work, which in most rulesets is the whole of it. Within these ages, the age is drawn by the life table. In every other dimension, a dependant has the default status.

A ruleset says neither the sexes nor the ages of the people held under a bond when a run starts. That they are adults, and equally women and men, is a starting assumption, which takes the number that a class keeps as the number of those kept to work. A town therefore starts with no children under a bond but those whom the document gives, and those who have the status [from a parent](#statuses) whom it gives. It has others only as they are born.

A dependant who is drawn is recorded as [kept by](#people) the bond or the term of their kind, and one who is hired has the term's occupation. Any other dependant or member of an institutional household who holds a status held under a bond is recorded as kept by a bond that gives it: the first by which the class keeps dependants, or the kind of institutional household admits its members, or if none of these gives the status, the first in the ruleset's list. A head, spouse, child or other kin who holds such a status has no bond recorded, since the household is not their master and nothing says who is. No term of hire is recorded for a hired dependant whom the document gives, or for a member who is hired, since nothing says which term it is.

These rules leave some things out:

- An occupation that only men or only women followed has both, unless the ruleset gives it a labour group of that sex.
- The young who leave home are not matched to the dependants who are hired, some of whom come from villages.
- A dependant held under a bond has no spouse or children in the household, and none lives apart from the master.

### Sizes of households

A household has a limit to its people where the document gives its `size`, or if it does not, where the [share](ruleset.md#dwelling-shares) of its home says how many it holds. If the people above are more than that, some are left out until the rest fit:

- first dependants, the kinds that the class lists last before the others;
- then children who are drawn, the eldest first;
- then the spouse, if one is drawn, but only to fit a `size`.

Everyone whom the document gives stays, and so does the head. A household whose `size` is more than the people above has more, until it has as many: first the children whom the least greater factors on births would give it, up to a factor of 2, and then dependants of the kinds that its class keeps, up to the most that the ruleset lets it keep. Its `size` holds even if its home holds fewer.

The people of a status held under a bond are no more than their share of all the town's people, as the priors of the city's own kind of settlement give it, at its midpoint. If the priors give no share, there is no limit. The people who hold the status already count towards it: those whom the document gives, the members of institutional households, and the dependants of a household whose `size` the document gives. Where the other households would together keep more than what is left, every class and every household goes short in proportion:

- Each kind of dependant of each class has its part, rounded down. The odd ones go one each to those with the greatest part of one left over, and of several with as much, to the class highest in precedence.
- The number of each is divided among the households that keep it in the same way, and of several with as much left over, by a draw for each household.

The room left by the dependants whom a household goes without is not filled again, by a child who was left out or by a dependant of another kind.

A town can still have more of the status than its share. The children of a bonded person whom the document gives take the status only after the dependants are counted, so they are not among those who count towards it. The number of holders that the result gives includes them.

A ruleset does not say who goes short, so this too is a starting assumption.

One factor on births, for the whole town, brings its ordinary households to the mean size that the ruleset's priors give, on average. It multiplies the chance of a birth in every year. It is 1 if the mean is within the range of the priors without it. Otherwise it is the nearest thousandth to 1, from a half to 2, that brings the mean to the range. If none does, as where most homes are those of a class that keeps many dependants, it is a half or 2, whichever is nearer to what the range needs, and the mean stays outside the range.

The mean at each factor is that of the households as they would be after everyone is left out whom the rules above leave out. So the mean that the result gives is the one that the town has. It counts dependants. A household whose size the document gives is not counted.

The factor makes up for the spouses missing for want of remarriage as well as for children. It is therefore not a measure of how many children people have, and it will be nearer to 1 for a ruleset that gives a rate of remarriage.

The result gives:

- the factor, and the mean reached beside the range;
- for each class and kind of dependant, the number that the households would keep beyond those whom the document gives, and the number they have;
- the number of ordinary households from which somebody is left out for want of room or to fit a `size`;
- the number of households whose people who are never left out are more than their limit;
- the number of ordinary households with fewer people than their `size`, and of those whose `size` is more than their home holds.

### Statuses

A person has the statuses that the document gives them, which these rules never change. In every other dimension, a dependant and a member of an institutional household have those that the sections above give. The family of an ordinary household start with the [default](ruleset.md#dimensions) in each dimension, and then have others by the rules below, in this order.

The head has the statuses that the household's [class](ruleset.md#classes) needs. In each dimension of the statuses that the class sits within, the head holds one of them. If every test of the class asks for a status, the head also holds one that a test asks for, as the head of a great household of High Medieval France is noble. A head who holds none of them has the first that the ruleset lists, of those in dimensions that the document leaves out.

A child has the status that the ruleset has them [take at birth](ruleset.md#dimensions): the mother's, the father's or the head's, if it passes to children, or else the default. If the mother or father is dead or absent, it is that of the other, who is the head. This holds for a child whom the document gives too, in the dimensions that it leaves out.

Then some people take a status that the [priors](ruleset.md#people-priors) of the city's own kind of settlement give a share of residents. The share is of all the town's people, at its midpoint, rounded down, and those who hold the status already count towards it. The shares of another kind of settlement are not used, so a kind whose priors give none has none of these. A default status is not given in this way, nor is one held under a bond, whose holders are the [dependants](#dependants).

The statuses are taken in the ruleset's order. For each, the ordinary households have turns, in an order drawn at random over all the classes together:

- A household is passed over if its head neither holds the status nor may take it. The class must be one that is open to the status. If every test of the class asks for a status, the head must still hold one of them after taking this one. A status that alone makes a household one of a class is open only to such classes.
- A person may take it who is an [adult](#dependants), who has the default in its dimension, not from the document, and whom at least one of the ruleset's [transitions](ruleset.md#transitions) into it admits by the statuses that it asks for. If there is no transition into it, any such adult may. A transition that is only there under some value of a switch counts as well, since the priors of a kind of settlement give a share only of a status that its people can come to hold.
- The head, the spouse and other kin take it if they may. The children then have the status that they take at birth from the parents as they are now. A child who is an adult may take the status itself as well, if there is a transition into it from the one that the child was born to. So a grown son of a burgess may be a burgess by living in the town, but a freedman's son, who was born free, is not a freedman.
- A household in which more people would take it than are still wanted is passed over, and a later one may have few enough.

The town has fewer holders than the share if every household has had its turn first, or if each one that is left would take more people than are still wanted. The result gives, for each status with a share, the number that the share comes to and the number who hold it.

A ruleset does not say which classes hold a status more often than others, so that all are as likely is a starting assumption.

These rules leave some things out:

- A wife's status is not worked out from her husband's. The wife of a noble is a commoner unless the document says otherwise.
- The wealth and the time in the town that a transition asks for are not used, since a household has no wealth here and nobody has a past. So the destitute may be burgesses.
- The age that a transition asks for is not used either, only whether the person is an adult. So a freed wife may be younger than any transition would free her. The children of a freed mother count as born after she was freed, and so as free from birth, however old they are.
- A dependant is never given a status by its share, though some freedmen and burgesses lived in the households of others.

### Actors and their funds

Each actor of the document becomes an actor of the run, and has every fund of its kind, unless it is seated outside the map. No others are made, so a body for which the ruleset has a kind and the document no actor, such as a craft's confraternity, does not exist in the run.

### Holdings

Each holding of the document becomes a holding of the run, with the same object, tenure and superior, unless it is of an [area of land in a rural unit](#land). A lot, a dwelling or the whole of a rural unit that is held of an area of land is held of nobody here. The holder is found in this way:

- An actor or an authored household that the document names is the holder.
- An open holding that is not a landlord's is held by the household that [lives there](#homes), if one does.
- An open holding that a landlord lets is held by a [landlord](#landlords).
- Any other open holding of a lot or a dwelling, such as a garden or a barn on a lot of its own, is held by a [household near by](#gardens-and-barns).
- An open holding of the whole of a rural unit has no holder. The households of the unit do not hold it, since each class of them is only a number. Nothing says which household of the city does.

A landlord, and the holder of a garden or a barn, is an ordinary household of the class that the document gives the holding, if it gives one, and the tenure must be [open](ruleset.md#tenures) to it: any household may hold on the tenure, and each status of the head holds property and is open. A tenure that only the members of a body may hold on is open to nobody here, since a run does not know the members. The holders that the document names, and the households that live by a holding, are not checked in this way.

Nobody comes to hold of themselves, or what is held of them. For a landlord, and for the holder of a garden or a barn, these households are passed over:

- one that lives on the lot, or on the lot of the dwelling;
- one that holds another holding in the same chain, above or below;
- the family of an actor that holds above in the chain, and a household that such an actor keeps.

If nobody else may have the holding, it has no holder.

A household that lives in a dwelling by none of the document's holdings has a lease of it, unless it is the family of the actor that holds the dwelling or is kept by that actor. This is an assumption: the document leaves the holding out, and somebody who lives in another's house usually rents it. The lease is held of a holding of the dwelling, or if the dwelling has none, of one of its lot. That is one at the bottom of a chain, of which no other holding of the same dwelling or lot is held. If there are several, it is the first of these, and among equals the first by identifier:

- an authored household's;
- an open one that is not a landlord's;
- an actor's;
- a landlord's.

The tenure of the lease is the first in the ruleset's list that is:

- of dwellings, and held of any holder;
- by the night if the dwelling's [share](ruleset.md#dwelling-shares) is let by the night, and otherwise for a number of years or at will;
- open to the household.

If there is no such tenure, or nobody holds what the lease would be held of, the household has no holding of its home.

### Landlords

The document says that a landlord lets a lot, and not who the landlord is. The landlords are the ordinary households of the richest [band of wealth](ruleset.md#bands-of-wealth) that any household of the run has, by the band of their class. This is an assumption: the document has the landlord live elsewhere in the town, and those who own houses to let are most likely to be rich. If no household's class has a band, the landlords are the ordinary households that hold the lot they live on, whether or not they hold their dwelling apart from it, or if there are none, every ordinary household. If the document gives the holding a class, the landlords are the households of that class instead.

The holdings are given out in the order of their identifiers. Each goes to the landlord with the fewest so far, among those who may have it. If several have as few, it goes to the first of them in an order drawn at random, by one draw for each household. A household has one count of what it lets, over the holdings with a class and those without. What it holds in other ways does not count.

These rules leave some things out:

- No landlord lives outside the town, and an actor is a landlord only where the document names it.
- A head tenant who takes a whole building and sublets it is there only where the document gives the chain of holdings.
- When a lease or a term of years began, and what is owed for it, are not given.

### Gardens and barns

The document does not say who holds an open lot on which nobody lives. It goes to a household that lives near by, which is an assumption: land is worked most easily from near by. The holdings are given out in the order of their identifiers, each by these tests in turn, among those who may have it:

- A household that holds the lot it lives on comes before one that does not. A household without a home has no such holding.
- The household with the fewest holdings from this rule so far comes first. Nobody therefore has a second while another who holds the lot they live on may have it and has none.
- The nearest household comes first. That is the one whose lot has its centre closest to the centre of the lot.
- Of several as near, the one whose home comes first in the order of the text identifiers has it.

### Land

Each rural unit of the document becomes a rural unit of the run, with the same land. Each holding of an area of land in it becomes a holding of land, with the same kind of land, tenure, superior, number and area. The holder is found in this way:

- An actor or an authored household that the document names is the holder.
- An open holding in a unit where [households live](#rural-households) is held by the unit's households of the class that the document gives it.
- An open holding in any other unit is shared out among the households of the city, as below. The fields around a town, which its own people work, are such a unit.

These open holdings have no holder:

- one that a landlord lets, and in a unit where nobody lives, one of which another holding of land is held, since nothing says who lets land;
- one whose class the document does not give, since nothing says who then works it;
- one in a unit where households live, but too few for any to be of the class that the document gives it.

The holdings that the city's households share are given out in the order of their identifiers. A household may have a holding if it is of the class that the document gives, the tenure is open to it, as for a [landlord](#holdings), and neither it nor the actor whose family it is, or that keeps it, holds above in the chain. If nobody may have it, it has no holder. Otherwise it goes to as many households as the number of holdings that it stands for, one each, by these tests in turn:

- Those with the least land of the same kind come first, so that nobody has two such fields while another who may hold them has none.
- Those with the least land in all come first.
- Those whose home comes first in the order of the text identifiers come first, and then the households without a home.

If the number of holdings is greater than that of the households, every household has one or more, as evenly as whole numbers allow, and those who come first by the tests have one more than the others. Only land that is given out by this rule counts in the tests. Each household's part becomes a holding of land of its own, with an equal share of the area for each of its holdings, to the square metre, and nothing of the whole is lost.

This is an assumption: the document gives how many hold land, and not which of the city's households they are. Counting land by its kind first shares out the arable that a household lives from apart from its pasture and woods, which are larger and are worth less.

### Rural households

A rural unit has the `households` that the document gives it, and those that its people [of a status](upper-layers.md#rural-units) form. These are as many as the people make at the usual size, to the nearest one with halves up, and one at least for each status. The usual size of a household is the midpoint of the size that the [priors](ruleset.md#people-priors) give for the city's kind of settlement, or if they give none for it, for the first kind that has one. People under a bond form no household.

The document does not give the classes of the households, but they follow in part from the open [holdings of land](#land) there. A holding here is one row of the document, which may stand for several.

- Each class has as many households as the largest of its holdings stands for. A household that holds arable also holds meadow and vines, so holdings of different kinds of land are not added together.
- The households that are left go to the classes in order of precedence, each up to the most that its holdings of any one kind of land come to together. In a village where 20 households own wheat land and 20 more rent some, 40 hold land if there are as many.
- The rest hold no land, and are of the last class in precedence that a household may be in by its head's occupation alone, with the default statuses, and that has no [test](ruleset.md#classes) for the idle. That is the labourers in High Medieval France and in Imperial Rome. If a ruleset has no such class, they are of its last.

If a unit has too few households for the largest holdings, each class has one, the highest in precedence first, as long as there are any. The others are divided in proportion to how many each class then lacks. The odd ones go to those with the greatest part of one left over, and of several with as much, to the highest in precedence.

These are assumptions, since the document may have the same household own some of the land of a kind and rent some more.

### Rural people

The people of the households that the document gives a rural unit are as many as they have at the usual size, to the nearest one with halves up. They have the default status in each dimension. The people whom the document gives besides are as many as it says. They have the status that it gives, or that of the bond that it gives, and the default in the other dimensions.

The people of one status or bond are divided among the bands of age and the sexes as a population is in which as many girls as boys are born, as many in each year, and all die by the ruleset's life table. There is no factor for the kind of settlement, since the country is of none. Whole numbers come from it in this way:

- The people of the life table stand in a line, band by band, the women of each before the men.
- The people of the unit are taken from the line at equal distances. A draw says where the first of them stands.
- So no part differs from its exact share by as much as one, and the parts add up to the whole number of people.
- Without a draw, every village of the same size would be rounded alike, and the country as a whole would have too many people of some ages and too few of others.

That the size of a household in the country is that in the town, dependants included, is an assumption, as is that people under a bond are of all ages. These rules also leave some things out:

- The households start without dependants under a bond, even where the ruleset has their class keep some.
- Dependants who are hired and live in, such as the ploughmen of substantial peasants, are among the people of the households and are not told apart.
- The classes and statuses of the people do not depend on each other. A household of a class that asks for a status has people of the default ones.
- Nobody is taken off for the young who have left home for service, and nobody is counted as married.

### Operators of establishments

Each establishment of the document becomes one of the run, with the same kind and premises. The operator that the document names, an actor or an authored household, runs it.

The document leaves other operators open, and gives the tenure on which they hold the premises. Only an ordinary household runs such an establishment, and only if the occupation of the kind's first [post](ruleset.md#kinds-of-establishment), which is taken as the operator's own trade, is open to it:

- a [test](ruleset.md#classes) of its class admits the occupation, and asks for no status or for one that the head holds. A class taken by birth has no tests, and needs none;
- the occupation is not enough to put a household in a class of higher precedence;
- each status of the head leaves the occupation open.

The operator is found among the first of these households in which there is one that may run it:

- those that live in the building, and hold their home, or the lot that it is on, on the tenure given;
- those that live elsewhere on the lot, or for open ground, anywhere on it, and hold their home or the lot in the same way;
- those that hold the lot on the tenure given, wherever they live. A mill or a workshop where nobody lives is run in this way.

If several may run it, these tests are applied in turn:

- One whose head has another occupation, from the document, comes after every one whose head has not.
- The one that runs the fewest establishments comes first, those that the document gives it included.
- The one whose home comes first in the order of the text identifiers comes first.

The establishments are taken in the order of their identifiers, so two in one building go to two households if two may run them, and otherwise to one. If no household may run it, it has no operator. The kind of owner that the document gives is not used, since a household that runs a business on its own premises is an occupier either way.

These are assumptions. The document says that somebody runs the establishment and not who, and a household that lives above its shop is the usual case.

### Occupations

The people whom the document gives an occupation keep it, and so do the dependants who are drawn with that of their term of hire. Others take one by the rules below, in this order. Nobody takes an occupation that one of their statuses closes, or whose [labour groups](ruleset.md#occupations) they are in none of. Which occupation a person takes does not change their class.

The members of an institutional household follow the occupations of its [kind's](ruleset.md#kinds-of-institutional-household) work in turn: each, in the order of their identifiers, takes the one that the fewest members follow so far, of those that they may, and the first in the kind's list of several. If the kind has no work, or none that a member may follow, the member has no occupation. How many follow each is an assumption, since the ruleset gives the occupations and not their shares.

Then the household that runs an establishment fills its posts, if it is an ordinary household. The establishments are taken in the order of their identifiers, and the posts of each in the order of its kind's list. Only a post whose first [source](ruleset.md#kinds-of-establishment) is the household is filled, since an earlier source has the first claim. A post has as many positions as the ruleset gives it, or one if the number depends on output, since nothing has been made yet. Each person fills one position at most, in all the household's establishments, and takes the post's occupation, with a [job](#jobs) that has no term of hire:

- One who has an occupation already fills only a post of that occupation. A servant is therefore not a baker's hand, and keeps to the household's work.
- The head comes first, then the dependants, the children, the other kin, and last the spouse. Of several alike, one who has the occupation already comes first, and then the one with the lowest identifier.
- The head fills only a position of the first post, or one of an occupation that the head has already. A widow who may not follow the trade of her late husband's shop still runs it, but does not become her own clerk. Somebody else in the household fills the first post if they may.

That order is an assumption: an heir or an apprentice is more likely to be at work in the shop than the wife, whose work in the household comes first. The head who fills no post of an establishment that the household runs has no occupation, unless the document gives one.

Then positions are [filled by hire](#posts-filled-by-hire), and those who are hired take the occupation of the post.

Last, the other heads of ordinary households without an occupation take one by the shares of occupations within their class, which are those of the [priors](ruleset.md#people-priors) for the city's kind of settlement, or if they give none, of the first kind that has them. The shares are of all the heads of the class, so the heads who have one of the occupations already count towards it, and the shops and the hired workers of a town are not added to its craftsmen and labourers.

An occupation that already has more than its share of the class's heads is set aside, and the heads who are left are shared among the others by their shares, as if those were all. This is repeated while another has more than its share. So where a town's yards hire more builders than the builders' share comes to, every other occupation of labourers has fewer heads in the same proportion.

The heads choose in an order drawn at random, among the occupations that they may follow and that are open to their class as a [first post's](#operators-of-establishments) is. One that is set aside is open only to a head who may follow no other. They choose in the way in which households choose [classes](#classes): each takes the one that is furthest below its share, or the first listed of several, and then they go round again until nobody changes. A head who may follow none of them has none, and so has one whose class has no shares, such as a noble.

The result gives:

- for each class and each occupation with a share, the number of heads who follow it and the number that its share of all the class's heads comes to;
- the openings: for each post that is not filled, the establishment and the number of positions left.

These rules leave some things out:

- The spouses, children and kin of heads have no occupation unless they fill a post of their own household's, though many worked for wages or at a trade of their own.
- No member of an institutional household fills a post of an establishment that it or its keeper runs, and nobody fills one with labour that they owe.
- The slaves and servants of a household that runs nothing have no occupation, but for those with a term of hire. A master does not hire out a slave.

### Posts filled by hire

The positions that the operators' households leave are filled by [hire](mechanisms.md#m31-term-of-hire), if:

- somebody runs the establishment. An actor or an institutional household hires as a household does;
- hire is a source of the post, and only the household comes before it in the post's list. The members of an institutional household and labour owed have the first claim where they come first, and nothing asks them yet;
- the post's occupation has a term of hire by which the worker neither lives with the employer nor holds a status for the term. The first listed is the one on which the worker is hired. A post without such a term stays open. A head would have to leave their household to live with the employer, as a servant may, and hire at the start changes nobody's status.

Those who may be hired for a post are heads of ordinary households:

- whose household runs no establishment;
- who have no occupation, or have the post's;
- whose class lives by the occupation: one of its [tests](ruleset.md#classes) names it, and asks for no status or for one that the head holds. The head of a smallholding is therefore not hired, though the class admits any occupation;
- who may follow the occupation, and to whose class it is open as a [first post's](#operators-of-establishments) is.

The positions go by lot, by the rule for [giving out places](claims.md#giving-out-places). All the positions of an occupation are one place, since nothing that a worker would choose by tells them apart. A head who may be hired in several occupations asks for them in the ruleset's order. Those who are hired in an occupation take its positions in the order of the establishments' identifiers and then of the posts, the lowest lot first.

These are assumptions:

- Every position that can be filled is filled, whatever the share of its occupation comes to. The number of positions is the ruleset's, and the document says which establishments there are.
- The lot takes no account of the distance from home to work, so some people work across the town from where they live.
- Whether an employer can pay is not considered either.

### Hours at the start

Everyone with a job is allotted the hours of [day 0](#the-first-day), as a household [allots them](economy.md#hours) at its weekly work. A run that is saved before its first day therefore has them.

### Accounts

Each household, each fund, each rural unit and each establishment has an [account](accounts.md#the-accounts) opened, with the money and goods that it starts with. The document gives none of them any, and the ruleset says what each needs and not what it has, so how much is an assumption. Nothing is drawn at random.

#### Households

A household starts with its [needs](needs.md) for a number of days, some of it in goods and the rest in money. The days of an ordinary household depend on its class:

- 7 if one of the class's [tests](ruleset.md#classes) is for the idle, whatever its band;
- 28 if the class is of the poorest [band of wealth](ruleset.md#bands-of-wealth);
- 364 if it is of the richest;
- 91 if it is of any other, or of none, or if the ruleset has only one band.

An institutional household has 28 days. One of a kind whose [residence](ruleset.md#kinds-of-institutional-household) is `part` starts with nothing, since its members eat at home.

For each need, the household has the good that it prefers. The need is that of the people in the household on the first day.

- If the good keeps for 28 days, the household has enough of it for 28 days in store, or for all its days if they are fewer, as far as there is room. A good keeps for 28 days if the ruleset gives it no `keeping`, or one over 28 days or more.
- The money for the need is what the good for all the days costs at its reference price, less what the part in store costs.
- Each of the two costs is rounded to the nearest base unit, with halves rounded to the even one. So what a household has for a need, in goods and money together, is worth the same whatever room it has. Where two needs are filled by one good, the worth of all of it may differ from the sum by a base unit.

Left out are:

- a need whose preferred good is a flow good, such as water, which cannot be held;
- a need that a household has only on the days of a [mark](ruleset.md#marks). The marks on which a good is forbidden are not considered either;
- the rungs of the ladder that are not needs, such as shoes, rent and dependants;
- the property that a class's wealth consists of, which is in the [holdings](#holdings-1) and is not made up in money.

The room is that of the [stores](ruleset.md#kinds-of-store) that the household has the use of, in kilograms of chargeable mass:

- the store of a dwelling of its class, if it has a home;
- the stores of the building as well, if its home is the only dwelling there and the building has no establishment but those that the household runs. Those of other buildings on the lot are not used.

An institutional household has the use of none, and so has money only. The goods take the room in the order in which the household meets its needs, but the [staple](ruleset.md#classes) that it works at home comes last. A good for which there is only some room is stored in part, rounded down to a thousandth of its unit or a whole item.

The households of the rural units have no accounts of their own. What they have is in the account of [the unit](#rural-units-1).

#### Farm stock

An ordinary household of the city that works land in a rural unit starts with more than any other of its class. The land that it works is what it [holds with nothing held of it](#rural-units). What people under a bond [work for it](economy.md#work-on-land), on an estate that is not held whole, is not counted. The whole of a unit is not counted, since what is kept there belongs to the unit.

A household grows its own grain if it works any land of a kind on which its class's staple is [grown](#the-first-day), and the staple is the good that it prefers for that need. It starts with enough of the grain to last until the next harvest is in: from the first day of the run to the last day of the next harvest, both included, which is a year if the harvest has the same dates every year. This takes the place of the 28 days of the staple, if it is more, so none of it is stocked twice. It is stored after the other goods, and as far as there is room.

- The money for the staple is what the good for the days of its class costs, less what the part in store costs, and never less than nothing. The money for its other needs is what any other household of its class has.
- What there is no room for gives no money beyond that. Grain beyond the household's needs, and that of other crops, counts as already sold and spent.
- The grain is not limited to what the household's own land would yield. It is assumed to have sold what else it grew and bought the staple with it.
- The grain that is lost in store over the year is not allowed for.

A household also starts with the teams that its land fills. Each task of a crop takes a quantity of some goods as [capital](ruleset.md#crops) for a number of hectares, such as two oxen and a plough for ten. The household has that quantity once for each full area of that size among all the land that it works on which crops with such a task are grown, land in fallow included. A household with less hires a team, and so has none. If tasks take one good in different quantities or for different areas, the household has the most that any of them needs, and not the sum.

A household also starts with the seed for its next sowing, since it had it from the last harvest. For each crop with [seed](ruleset.md#crops) and no switch condition, or one that holds while each switch has its default value, it has the seed of the area on which it grows the crop, rounded up to a thousandth of the good's unit or a whole item. The area is the crop's share of the courses of its kind of land, as a second crop too. A crop has none if its harvest ends before its next sowing does, since it is in the ground already, or if the date of either is not worked out.

Teams and seed take no room in a store, and need not fit in one. The fodder of the animals is not given, nor are the herds of any holder.

#### Funds

A [fund](ruleset.md#funds) starts with:

- the stock of a good that its surplus rule holds as a reserve, in full, whether or not its actor has a store with room for it. A reserve of money is not filled, since a chest that held it would have much of the money in a small town;
- money for a year of its charges that are a fixed sum, and of those that are a sum for each member of an institutional household, for the people in the households of the kind that the actor keeps. A fund that receives its rents once a year is then able to pay until they have come for a whole year.

These charges are left out:

- a remittance, which is paid out of what is collected for it;
- purchases for a stock, which are made when there is too little of it;
- a [distribution](ruleset.md#distributions) that opens on an occasion, which may not come in the year;
- a share of the fund's revenue, or what remains, since it has received nothing yet;
- a sum for each holder of an office, since a run does not say who holds one.

A fixed sum counts in full, though the ruleset makes it the most that the fund pays.

#### Rural units

A rural unit starts with no money, and with what its people have left of the last harvest of the land that they work:

- If the unit has households, they work all its land but what a household of the city [works itself](#farm-stock).
- If it has no households but has people under a [bond](#people-of-a-rural-unit), they do the same if the unit is held whole. If it is not, they [work all of it](economy.md#work-on-land), whoever holds it.
- If it has no people, nobody works its land for it.

Land counts with the tenure on which its holder has it, less what is [held of it](#rural-units), which counts with its own. Land in no holding has no tenure.

Each crop counts that has no switch condition, or one that holds while each switch has its default value. What is left of it is, for each of its outputs, rounded down:

- the output of a hectare, on the crop's share of the courses of its kind of land, as a second crop too;
- less the shares that the [dues](ruleset.md#dues) on the tenure take at the field of that output;
- for the days from the first day of the run to the last day of the crop's next harvest, both included, out of those from the end of its last harvest to the end of the next.

If the last harvest ended on the day before the first day of the run, it has just come in. All of it is left, as it was reaped, such as grain in the sheaf. Otherwise only part is left, and the rest of the year's work on it is done. It has gone through the first [recipe](ruleset.md#recipes) in the ruleset's order that is worked in a rural unit or a household, in no season, with that good as its only input, and with no switch condition or one that holds by default. So the must of the last vintage is wine. A good with no such recipe stays as it is.

The people of a unit also start with what they use in the first 28 days, as if they had worked in the 28 days before the run as they do in it. What they use is what they would [eat and burn](population.md#eating-in-a-rural-unit) from a store with all of these:

- what is left of the harvests;
- what the recipes above would make of the whole of a harvest that has just come in, such as the grain of its sheaves;
- what the sites on the land that they work yield in 28 days at their capacity. Land has as many sites as whole ones fit on all its area of the kind, and the recipe is the first in the ruleset's order for the kind of site that takes no input, has no season and is in force;
- what their herds yield in 28 days with all the labour that they take, each good rounded down.

A unit has as much of each good as they use of it. What the harvests do not already give of it comes from a harvest that has just come in, as far as that goes, and otherwise from the sites and the herds. A harvest gives up what the recipe takes for it, so the grain that is threshed is no longer in the sheaf. If they use less than there is, nothing more is made or gathered.

These are assumptions:

- No fodder is threshed for the herds. In both rulesets they graze at the time when the main harvest ends.
- The yield is the crop's mean one. Grades of land and the variation of harvests are not considered.
- The harvest is used evenly over the year. What a unit has sold of it, or owes to anyone but by a share, is not considered.
- Seed that has been sown since the harvest is not taken off what is left of it.
- A due takes its whole share. Who is [liable](ruleset.md#levies-and-transfers) for it, its exemptions, and the share of those liable who comply are not considered.
- Dues that the document lays on single holdings, such as a tithe, are not taken off, nor are those of land that nobody holds.
- The share that a landlord has taken is in nobody's account, and counts as already sold and spent.

#### Establishments

An establishment starts with its [working capital](ruleset.md#kinds-of-establishment) for the number of weeks that the ruleset gives its kind. That is one week's inputs as goods, and money for the inputs of the other weeks, at their reference prices, and for the wages of all of them. The ruleset reckons working capital from the last week's output. A run has no last week when it starts, so an establishment is taken to have made the lesser of its share of what the town needed and what its hands can make.

What the town needs in a week is worked out from the [needs](needs.md) of the households of the city, institutional ones included, for 7 days, and from the goods that their [ladders](ruleset.md#ladders-of-wants) give by the year. What all of them need of a good is added up exactly, and rounded up once:

- For each need it is the first good, in the household's order of preference, that an establishment of the town makes. The marks on which a good is forbidden are not considered.
- If no establishment of the town makes any of the goods, nothing is asked of the town for that need. It is met from elsewhere, or by work at home.
- A good that a ladder gives by the year, such as shoes, is needed if an establishment of the town makes it. The quantity of a year is spread over 365 days.
- Left out are the [staple](ruleset.md#classes) that a household works at home, and a need that it has only on the days of a mark. An institutional household whose members eat at home needs nothing.
- The households of the rural units are not counted.

A [recipe](ruleset.md#recipes) counts if an establishment works it, for itself and not for a customer, in no season, and without a switch condition or under one that holds while each switch has its default value. It is worked for the first of its outputs, and the others are by-products. An establishment makes a good if somebody runs it and it has somebody of each occupation that the recipe takes.

- What is needed of a good is shared equally among the establishments that make it, and the share of each equally among its recipes for that good.
- The inputs of those batches are needed too. An establishment that makes one of them for itself makes all that it uses, and asks nobody else for it. The rest is added to what the makers of the inputs share in turn. So flour is needed for bread, and grain for flour. All that is needed of a good is known before it is shared.
- Recipes may form a circle, in which a good is made in the end from itself. They are followed from each good to its inputs depth first, with the goods, the recipes and the inputs in the ruleset's order. An input that leads back to a good on the way to it is not followed: nobody is asked to make what the recipe uses of it, but the establishment still starts with it, even if it makes that good itself. Which input that is depends only on the ruleset.

The hands of an establishment are the people who have [jobs](#jobs) there, each in the occupation of their post. A position that nobody fills adds neither work nor wages. Each person works 7 days of 12 hours, less the ruleset's [allowance](ruleset.md#working-time) for a day in no season. These are the hours of an average day of the year, so what an establishment holds doesn't depend on the season in which the run starts. If those of an occupation have too little time for its share of what is needed, the establishment makes less by all of its recipes, in one proportion: the least, over its occupations, of the time that there is to the time that the whole share would take. Others are asked only for the inputs of what it makes, so a mill has no more grain than its bakers can use.

The needs are therefore shared out in rounds, each from the start:

- In the first, every establishment is taken to make its whole share.
- After each round, the proportion of each establishment is worked out from its whole share in that round. In the next, it asks others for the inputs of that part of its share.
- The rounds end when no proportion changes. Customers settle before those who supply them, so there are few. There are never more rounds than the ruleset has goods, a limit for establishments that supply each other, which might otherwise need many. What each of them makes then still fits its hands, though its suppliers may have been asked for a little more or less than it uses.

Work is counted in millionths of a batch, and every amount that is not whole is rounded up. At the end, the batches of each recipe are rounded up to whole ones, even if they take a little more time than there is, so an establishment that is asked for anything can make a batch.

The goods are the inputs of those batches, but for flow goods, such as water, and those that the establishment makes for itself. It has them whether or not its building has a store.

The wages are those of the people who are hired, by the first rate of the [term of hire](ruleset.md#terms-of-hire) for the kind of settlement that is for no season:

- A person hired by the day or for a term is paid for all 7 days of each week.
- One hired by the piece is paid for an equal share of the batches that take the occupation, rounded up to a base unit.
- One who is paid in anything but money, or not at all, adds nothing.

An establishment that nobody runs has an account with nothing in it, and makes nothing. One that only buys and sells has no goods, since the ruleset does not say what it sells, and money only for wages.

These are assumptions:

- Rest days, feasts and the length of the day in each season are not considered, so an establishment may be given more than it can use in its first weeks.
- The makers of a good are taken to have equal shares, whatever their hands. What one of them cannot make is not passed to the others.

The accounts of the households are filled in the order of their identifiers, then those of the funds, those of the rural units and those of the establishments. Last comes the [money good](#money-and-goods-at-the-start), if the ruleset has one.

### Draws

Each random draw is keyed by the run's seed, its purpose, and the text identifier of the home it is for, or of the authored household if it has no home. For a person whom the document gives, the birthday is keyed by their own identifier, and so is an age that is drawn for a child, other kin, a dependant or a member of an institutional household. The age of the head or spouse of an ordinary household follows from the draws for the household. The draw for people of a rural unit is keyed by the unit's identifier and their status or bond, so adding a unit, or people of another status, leaves the others as they were. A draw for a child is also keyed by the year of the marriage, one for a dependant by their kind and their place among those of the kind, and one for a member of an institutional household by their place among those who are drawn for it. Changing or adding one home therefore leaves the draws of every other home as they were. These results depend on the whole town, and may still change:

- the class of a household that chooses among several, since the shares are of the whole town;
- the factor on births, and so which children are there;
- which households have fewer dependants than they would keep;
- which households take a status that a share of residents hold;
- the number of people in an institutional household whose places are for each thousand residents;
- the landlords of lots that are let, if the new home is a landlord's;
- the holders of gardens and barns, if the new home is near one. It may take one from its holder, who then takes another's, and so on for several of them;
- which households of the city hold land in the rural units, if the new home's is of a class that holds some;
- who runs an open establishment, if the new home is on the same lot, or its household comes to hold that lot;
- who is hired, and where, since the positions go by lot over the whole town;
- the occupations of the heads of a class, which are shared out over the whole town;
- the 64-bit identifiers. Dwellings and actors are numbered in the order of their text identifiers, and funds in the order of their actors, and then of the list of the actor's kind. The document's holdings are numbered in the order of their text identifiers, and then the leases that it leaves out in the order of their dwellings. Rural units and establishments are each numbered in the order of their text identifiers. The holdings of land are numbered unit by unit, and in a unit in the order of theirs. Those that households of the city share come after all the others, unit by unit too, and each household's part of one in the order in which they are given out. Households are numbered in the order of their homes, and then those without a home in the order of their own text identifiers. People are numbered in the order of their households, and within one the head, the spouse, the others whom the document gives then the drawn children, eldest first, and then the drawn dependants, or the drawn members of an institutional household.

The purposes have numbers, which never change and are never given to another purpose:

- 1 and 2, the choice of lots by the generator of the reference towns;
- 3, the turn in which a household chooses its class;
- 4 to 6, whether a head never marries, and the sex and the age of one who has not;
- 7 and 8, how long ago a couple married, and who of them lives;
- 9 to 12, a child's birth, sex and survival, and whether they have left for service;
- 13, a birthday;
- 14, the age of a child, other kin, a dependant or a member of an institutional household whom the document gives;
- 15 and 16, the sex and the age of a drawn dependant or member of an institutional household;
- 17, the turn in which a household has an odd dependant;
- 18, the turn in which a household takes a status that a share of residents hold;
- 19, the turn in which a landlord has a holding, among those with as few;
- 20, where the people of a rural unit are taken from the life table;
- 21, the turn in which the head of a household chooses an occupation;
- 22, the lot of the head of a household who may be hired;
- 24, whether the part of an animal or other item that a herd yields counts as a whole one. It is keyed by whoever keeps the herd, the unit it is in and the herd, as in the digest, and by the day;
- 1000 and 1001, the ruleset and the city that the generator of [synthetic cities](synthetic-city.md) makes.

## Money and goods at the start

Money and goods are conserved over all [accounts](accounts.md) ([Design](../Design.md), "The economy"), and a run's opening balances are no exception. The money that households, establishments and funds hold when a run starts is entered against the issue account, and the goods that they and the rural units hold against the production account. Each of these two accounts therefore starts below nothing by what the others hold, and the sum over all accounts, of money and of each good, starts at nothing and stays there.

Where the ruleset has a [money good](mechanisms.md#m5-money-good), the issue account also starts with a stock of that good, worth at par all the money in existence, and rounded up to a thousandth of the good's unit or a whole item. That stock is worked out once every holder has its money, and is entered against the production account, as the goods that others hold are.

## Travel

A run holds, for [travel](travel.md):

- the bounds of the city when the run started, from which its [plane](terrain.md#the-plane) follows. They never change;
- whether the travel tables have been made for the streets as they are. It is false when a run starts, and after an edit until the next step;
- how the nodes of each network that the city has are grouped into [zones](travel.md#zones);
- the [facility of each kind](travel.md#what-is-kept) that each household uses, and the distance to it in metres. A household that ends uses none.

In the digest the first two are the columns `travel.west`, `travel.south`, `travel.east`, `travel.north` and `travel.current`, of one row whose identifier is 0. The bounds are in decimetres. The groupings are `travel-networks.grouping`, which is 1 for a zone for each node, 2 for cells and 3 for cells that levy points don't divide, and `travel-networks.side`, the side of the cells in metres. The row is the number of the network: 1 on foot, 2 by cart and 3 on water.

A facility in use is `facility-uses.water` or `facility-uses.structure`, whichever it is, and `facility-uses.metres`, the distance plus one. A well of the household's own has only the last. The row is the identifier of the household, with the number of the kind above its 53 bits.

The tables themselves are not part of the run state, since they follow from it and from the streets. Neither are the [facilities](travel.md#what-is-a-facility) of the city, which are read from the place when a run starts or is loaded, or their places on the foot network and the nearest to each node, which are found with the tables.

## The digest

The digest of a run state is a 64-bit number that stands for all of it. Two states with the same digest are taken to be the same. Tests compare digests to show that a run gives the same result on every platform, and that saving and loading a run changes nothing.

- Each value is hashed with the name of its column and the identifier of its row, and the digest is the sum of the hashes, modulo 2⁶⁴. It does not depend on where rows are stored.
- A row may have several values in a column if no two of them are the same. Their order does not count.
- A text is written as its key, which is the `text_key` of `tenure_core::random`. The key of a text is the same on every system and in every version. A feature of the city has its identifier's key as its row.
- A reference to another row is written as the row's identifier, never as a handle. A reference to a feature of the city is written as the key of the feature's identifier.
- A list whose order counts, such as the points of a street, is mixed in order into one word, and an empty list is zero. A list whose order does not count, such as the works on a street, is written as several values.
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
