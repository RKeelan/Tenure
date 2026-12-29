# Population

This document specifies what the simulation does to the people of a run from day to day. It covers eating, burning fuel and the record of going short.

What a household needs, in which order, and which goods fill each need are in [What a household needs](needs.md). That a household uses its own stock before it buys is in [M29](mechanisms.md#m29-household-consumption). The people, the accounts and the order of a day's work are in [The run state](run-state.md), [Accounts](accounts.md) and [The simulation step](simulation-step.md).

## Eating

Every household eats and burns fuel once a day, in the consumption system. Buying comes before it, so what a household buys on a day it can eat on that day. Eating takes goods only from the household's own account. What lies in the account of an establishment is not eaten, even by the household that runs it: a baker's family eats bread that is in its own stock, and not the bakery's.

### Who eats

Everyone in a household eats there every day. A worker whose keep is to eat at the employer's table on days worked eats at home too, since nothing says which days are worked. An institutional household whose residence is `part` eats nothing, because its members eat at home.

What a person consumes depends on their age. For this, a person's age is what it was on the last day on which their household did its [monthly work](simulation-step.md#weekly-and-monthly-work), or on day 0 if that day has not come. A person born since then is aged 0. A birthday therefore counts from the household's next monthly work, and the daily pass never has to visit people.

What each household needs in a day is worked out when the run starts or is loaded, when the household's people, their statuses or its standing change, and at its monthly work. It is kept beside the household. It follows from the rest of the run, so it is neither saved nor in the digest.

### What is eaten

The household takes its needs in their order. For each need:

- It takes the goods that fill the need in their order of preference, passing over any that it has none of.
- If its stock of a good fills what is left of the need, it uses the quantity that does so, [rounded up](needs.md#the-goods-that-fill-a-need), and the need is met.
- If not, it uses all its stock of that good. What that fills is rounded down to a millionth of a unit of the need, and the household goes on to the next good.
- What is left after the last good is the shortfall.

A need sees what the needs before it have left. So where two needs are filled by the same good, the later one goes short first.

A household eats its fill for as long as it has anything. It doesn't eat less to make its stock last. The seed of its next sowing is part of its stock, and is eaten only when nothing else fills the need. The same holds for a [rural unit](#eating-in-a-rural-unit).

Some things are treated more simply than in the documents above:

- A need whose preferred good is a flow good, such as water, counts as met, and nothing is taken for it. In any other need, flow goods are passed over.
- A staple that the household works at home, such as grain, is used as it is. Milling and baking take no time and no firewood beyond the household's need for fuel.
- Nothing spoils.

## Eating in a rural unit

The people of a [rural unit](run-state.md#people-of-a-rural-unit) are numbers, and all of them eat from the one store of the unit. The code that says who eats alike there is in `crates/tenure-sim/src/rural/needs.rs`.

### Who eats alike

What the people consume follows from their sex and their [band of age](run-state.md#people-of-a-rural-unit), by the [scale](needs.md#who-eats).

The people of the unit's households eat by the ladder of their class. Nothing says who is of which class, so the classes share what they all consume in proportion to the number of households of each. Such a household has no grade, and its head has the default statuses.

The people under a bond eat [as their masters say](upper-layers.md#rural-units). Several masters share what they all consume in proportion to the area of the land that each of them holds with nothing held of it. By the kind of master:

- those of a household of the city eat by its ladder, with its grade and the statuses of its head, and by every rung of the ladder that is for a need;
- those of a class of the unit's own households eat as that class does;
- all others eat by the ladder of the class that is last in precedence.

Parts are rounded so that they sum to exactly what is shared. If a unit has people and nothing to share them by, they eat by the ladder of the class that is last in precedence.

An actor's rations, and those of an institutional household, are not used for the people under its bond in a rural unit. They would take the place of that last ladder.

### How a store is shared

Those who eat alike are a group. A store fills the needs of its groups for several days at once, by the [rules for a household](#what-is-eaten) and these:

- The days are divided by which marks fall on them, since a [need or a good](needs.md) may depend on that. Each group asks for each kind of day by itself, for as many days as there are of it. A mark that is only for some [kinds of settlement](ruleset.md#marks) falls on no day in the country.
- The first need of each group is met first, then the second of each, and so on.
- For a need, every group asks for the good that it prefers of those in the store. If there is too little of one for all who ask for it, they get it [in proportion](claims.md) to the quantity that each asks for, and then go on to their next good. The odd thousandths go to the same groups each time, since nothing keeps count of who had them.
- The [seed of the next sowing](#what-its-animals-eat) is kept back at first. When the rest of the store has filled what it can of every need of every group, the seed fills what is left of them, in the same order.
- A good also counts as in the store if a household recipe in force, with no season, makes it from a good that fills the staple need of some class, as it does bread from grain. The grain is then used, at the rate of the recipe. If there is some of the good itself, that is used first. This holds for every group, whether the class has a staple or not.

The code is in `crates/tenure-sim/src/needs/filling.rs`.

### When a unit eats

A unit eats at its [monthly work](simulation-step.md#weekly-and-monthly-work), for the 28 days from that day. On day 0 every unit eats, for the days until its first monthly work after that. It is the first thing that a unit does at its monthly work. What its herds have [yielded](economy.md#rural-units) since the last is there by then, since it comes in the evening before.

What the people use, and then what the animals use, goes from the unit's account to the consumption account, as one [transfer](accounts.md#transfers) of each good. The code is in `crates/tenure-sim/src/rural/eating.rs`.

### What its animals eat

The [herds](run-state.md#herds-of-a-rural-unit) of a unit eat after its people:

- A herd grazes on the days of the mark that its [`grazing`](ruleset.md#herds) names, and takes nothing from the store for them. It grazes all year if it has no such mark.
- For every other day, each animal takes what its livestock's [`fodder`](ruleset.md#goods) gives. The goods that fill the need are taken in the order of its members, and nothing that is forbidden to people is forbidden to animals.
- The herds [share](#how-a-store-is-shared) the store as groups of people do.
- The animals leave the seed of every crop that is sown before its next harvest, on all of the land that the unit's people work. What can still be threshed from the sheaves in the store counts as part of that seed, so that much less is left of the grain itself.

The people come first, and they [eat the seed](#what-is-eaten) only when nothing else fills a need.

## Going short

A run keeps two records of shortfall for each household, hunger and cold.

### What counts

A need in the ruleset may have the field `shortfall`, which is `hunger` or `cold`. Going short of a need without it is not recorded. In both rulesets the needs for the staple count as hunger and the need for fuel as cold, so a household without meat or wine isn't hungry.

A good in an institutional household's rations counts as the needs that it fills do. If it fills both a need that counts as hunger and one that counts as cold, it counts as hunger.

### A day's shortfall

A day's hunger is the part of the need that was not filled, in thousandths, rounded up: 0 for a household that ate in full and 1000 for one that had nothing. It is the household's shortfall in adult-equivalent days, divided by its adult-male equivalents. So it doesn't grow with the size of the household, and everyone in the household goes short alike. Cold is worked out in the same way.

If several needs count as hunger, the day's hunger is the mean of their shares. A need given at two rungs of the ladder is first added up as one need. Each good of an institution's rations is a need of its own.

### The record

Hunger and cold are added up by week. The weeks are those of the run: week 0 is days 0 to 6, for every household. A week's sum is from 0 to 7000.

The ruleset's [mortality factors](ruleset.md#mortality) read the sum over a number of days before the day of reading, the window. It is made from the weekly sums:

- the current week's sum counts in full, and so does that of each earlier week that is wholly inside the window;
- a week that is partly inside counts by its share of days inside, as if its shortfall had been the same every day.

The sum is therefore exact when the window begins with a week, and otherwise off by no more than one week's unevenness.

A run keeps the current week and as many before it as the longest window reaches into. If the ruleset gives no window, as for a ruleset in which hunger has no effect on deaths, it keeps four weeks before the current one, so that the record can still be reported. A window may be at most 364 days, and a run with a longer one doesn't start.

A weekly sum takes 2 bytes. High Medieval France has a window of 30 days for hunger and 14 for cold, which takes 6 weeks and 3, or 18 bytes a household. That is 1.1 MB for the 60,000 households of a city at the [ceiling](../Design.md#scale-and-budgets).

The sums are part of the run state. They are in the digest and in [snapshots](snapshots.md) as a table with a row for each household, kind of shortfall and week whose sum is not 0. A household's sums go when it ends.

## The work of a day

### The bulk pass

Eating is one pass over the households' accounts. It takes from each stock directly, and doesn't make a transfer for each. When it ends, it enters what was used of each good as one transfer from households to the consumption account, in the category of consumption. The balances and the totals are the same as if each household's use had been a transfer of its own, and the rules for [transfers](accounts.md#transfers) hold. In particular, no stock goes below nothing, and one that comes to nothing has no row.

The order in which the households are visited has no effect, since each uses only its own stock. A household's account is found from a place kept beside the household, and not through the index of owners.

### Rows touched

The rows [touched](simulation-step.md#what-the-host-measures) by eating are every household and every row of the households' stocks, each once. With about 10 goods a household, that is about 660,000 a day at the ceiling.

The record of shortfall is part of the household's row, and is not counted apart.
