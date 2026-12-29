# What a household needs

This document specifies what a household needs in a day: how much of each need, and which goods fill it. Buying, eating and the stocks that a run starts with all go by these amounts. They follow from the ruleset, the household's standing, and the people who eat in it that day. Nothing here is drawn at random or kept in [the run state](run-state.md). The code is in `crates/tenure-sim/src/needs.rs`.

What the household gets is a separate matter. It depends on its stores, its money, the prices of the day and what the markets have ([M28](mechanisms.md#m28-ladder-of-wants), [M29](mechanisms.md#m29-household-consumption)).

## Who eats

- Everyone in the household eats there, the head's kin and the dependants who live in alike: servants and apprentices whose keep is to live in, and slaves and others under a bond who live with their master. All of them eat by the class of the household.
- A person hired without keep, or under a bond but living apart from the master, belongs to a household of their own and eats there. So does one whose keep is to eat at the employer's table on days worked, except on those days. Then they count in the employer's household and not in their own.
- Whoever asks what a household needs says who eats in it that day, and so settles both cases.

An ordinary household has a class. The [scale](ruleset.md#household-consumption) gives what each person consumes as a share of what a man does, by sex and age, from the day of birth. An infant thus has a share of every need, and what the mother eats for it is not counted besides. The shares add up to the household's adult-male equivalents, in thousandths.

The [run state](run-state.md#people) says how a person's age is reckoned.

## An ordinary household

The household has a need for each rung of its ladder of wants that is for a `need`. The amount is the rung's quantity times the adult-male equivalents, and is exact: thousandths of a unit times thousandths of a man are millionths of a unit.

- The needs are in the order in which the household meets them, and it gives up the last first. That is the order of the ladder, but the rungs that are `obligatory` for the household come before the others, in the ladder's order among themselves. They are those that name its grade or a status that its head holds.
- The ladder is that of the household's grade, or that of its class if the grade has none.
- A class may have no ladder of its own if every household of it is in a grade that has one. Its last grade then takes any household that meets no other's condition, so a household whose grade is not known is taken to be in the last. Where the class has a ladder, such a household goes by that, and no rung is obligatory for it by its grade. Loading refuses a class with a household that would have no ladder.
- A need given at two rungs is two needs.
- A rung with marks is a need only on the days of those marks. The answer gives the marks, since it does not depend on the date.

A ladder's other rungs are not needs. They are goods bought by the year, such as shoes, and dwellings, dependants, assets, gifts and dues. Fodder is a [need of animals](population.md#what-its-animals-eat) and is not among these.

## The goods that fill a need

A need gives its goods in the household's order of preference:

- the class's own order, if the need has one for it, or else the order of the need's members;
- but where the need is the class's [staple](ruleset.md#classes), first the good that the household works at home, and next the one that it buys ready when it lacks the time.

Each good says how much of it fills a unit of the need. The quantity that fills an amount is rounded up to a thousandth of the good's unit, or to a whole item, so that it is always enough. An amount for several days is multiplied first and rounded once.

- What a recipe worked at home takes besides the staple, such as the firewood for baking, is not part of the need. It is used when the recipe is worked.
- Every need has a good, since loading refuses one with none. A flow good such as water may be the only one, and it cannot be kept in store.
- A good may be forbidden on the days of a mark, to everyone or to those of some statuses. A household goes by the status of its head. The good keeps its place in the order, and the answer says when it may not be used.
- If every good of a need is forbidden on a day, the household goes without it that day.

## An institutional household

An institutional household has no class and no ladder. It needs the daily rations that its [kind](ruleset.md#kinds-of-institutional-household) gives. Each good of the rations is a need that only that good fills, and its amount is the sum over the people who have it.

- A ration is for a labour group, whose sex and ages say who is in it. A person in several groups has the first of their rations.
- The [occupation](run-state.md#people) of a person is not used. A ration by rank, which names one, is therefore had only by the people of a group that has no ration for all of it. They have the first that the kind gives for the group.
- A person in no group with a ration has none. Examples are a child in a hospital that feeds men and women, and a woman in a priory that feeds men.
- The scale does not apply, since a ration is already stated by sex and age.
- The members of a kind whose residence is `part` eat at home, so they count in the household where they eat and not here.
- A kind without rations needs nothing here. Its members feed themselves from their pay or from what they bring.
