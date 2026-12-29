# Competing claims

Several rows of a run may want more of a thing than there is: a home, a post, a short good. The system concerned gathers all the claims, settles them together, and then applies the result ([Design](../Design.md), "Determinism"). This document specifies how claims are settled. There are two rules, one for a quantity that can be divided and one for places that cannot. The result of either depends only on the claims, the claimants' identifiers and the random numbers it is given, and never on where rows are stored or the order in which claims were gathered. The code is in `crates/tenure-sim/src/claims.rs`.

## Dividing a quantity

A quantity is divided in proportion to what each claimant sought. If there is enough for everyone, each gets what they sought. If there is not:

- the shares sum to exactly what there was;
- each share is the claimant's exact share rounded down or up to a whole unit, so nobody gets more than they sought;
- over many days, a claimant's shares average the exact share.

The claimants are taken in the order of their identifiers. The first starts with a random remainder, which is less than one unit. Each is given the whole units in the exact share plus the remainder that came to them, and what is left over goes to the next as their remainder.

Units left over from rounding are not given to the largest fractions, as `apportion` in `tenure_core::fixed` gives them, because a small buyer who always has the smallest fraction would then lose every day.

This rule divides:

- the stock of a short market among its buyers, and a day's sales of a good among the owners who have it there, by their stock ([M17](mechanisms.md#m17-market));
- the people without a job among those who call hands for the day, for each occupation ([The economy](economy.md#who-is-called));
- the capacity of a full leg among shipments, where its kind serves them in proportion ([M22](mechanisms.md#m22-route-leg));
- the area of land that changes hands in a rural unit, by sale ([M40](mechanisms.md#m40-transfer-of-a-holding)) or because it is open to any taker ([M38](mechanisms.md#m38-tenure)). A row of a rural unit stands for many households, so what it seeks is an area and not one holding;
- a good in the store of a rural unit among those who eat from it ([Population](population.md#how-a-store-is-shared)). It starts with no remainder and not a random one, since a run does not keep who had which part.

Where some claims come before others, as those with first refusal do, the quantity is divided one rank at a time. Each rank shares what the ranks before it have left.

A full leg does not always divide its capacity. Unless its kind says otherwise, it serves shipments in order of arrival, and another kind serves official traffic first and the rest in order of arrival. Both serve the shipments in turn until the leg is full, and are not settled by the rules here.

## Giving out places

A place has a number of openings, such as one for a home and several for the posts of a workshop. A claimant has a list of the places it would take, the one it would most like first, and gets one whole place or none.

- Each claimant asks for its first choice.
- A place with more claims than openings keeps the best. They are compared by rank, the lowest first, then by the claimants' lots, and then by their identifiers.
- A claimant who is refused, or who is put out by a better claim, asks for its next choice at once. One with no choices left gets nothing.

Nobody is therefore refused a place on their list that goes to a worse claim than their own, or that stays open. Claimants ask for each choice only once, so it ends. The result is the same in whatever order the claimants ask.

The system that gathers the claims limits every list to a number of choices that does not grow with the city ([Cost](#cost)). Only the places on a claimant's own list are certain not to be left open, so someone may get nothing while a place that is not on their list stays open. Places that are all alike are therefore one place with several openings, and one choice asks for all of them.

A rank belongs to a claim, and may differ between the choices of one claimant. Kin with first refusal of a home rank first for that home, and as others do for every other. A lot belongs to a claimant and is the same for all its choices, so that a claimant has the same luck wherever it asks. A lower lot is better.

This rule gives out:

- homes, by first refusal, then to households without a home, then to the rest ([M62](mechanisms.md#m62-movement-of-persons-and-households)), and lots and buildings for private building in the same way ([M65](mechanisms.md#m65-private-building));
- holdings for sale outside a rural unit, by first refusal ([M40](mechanisms.md#m40-transfer-of-a-holding)). One that is sold in parts is divided before the matching, and each part is a place of its own;
- holdings regranted to the member with the least land or to the highest bidder ([M38](mechanisms.md#m38-tenure)). The caller puts the claims in that order and gives each its position as its rank. Equal claims share a rank, and so go by lot;
- vacant places on the list of a distribution, by lot ([M46](mechanisms.md#m46-distribution)). Where the late holder's household comes first, those households are settled before the rest, each for its own vacancy. The places left are one place with several openings;
- the wells and other facilities that households visit, by the minutes of walking there, and then to those that use the facility already ([Travel](travel.md#giving-out-the-facilities));
- the lots of a foundation, by lot, by rank or in order of arrival ([M53](mechanisms.md#m53-foundation)). An order of arrival is given as the rank.

Since a claimant gets at most one place each time, a household or an actor buys at most one holding at each monthly matching, and builds on at most one lot at each monthly pass, however much money it has. The claims on lots in all the districts are settled together, so a builder does not get a lot in each district.

## Where a mechanism gives no rule

Some mechanisms limit a thing without saying who goes short.

Places go by lot, all claims having the same rank:

- posts filled by hire ([M30](mechanisms.md#m30-occupation-and-posts), [M31](mechanisms.md#m31-term-of-hire));
- the places of an institutional household that admits by a test of need ([M34](mechanisms.md#m34-institutional-household));
- holdings open to any taker outside a rural unit ([M38](mechanisms.md#m38-tenure)).

Quantities are divided in proportion to what was sought:

- the day's capacity of a facility in a flow good, such as water at a well, among its users ([M10](mechanisms.md#m10-flow-good));
- the stock of an open distribution ([M46](mechanisms.md#m46-distribution));
- what the land under a common right yields ([M16](mechanisms.md#m16-common-right)).

## Random numbers

The caller draws the random numbers, with the keyed function of `tenure_core::random`. A draw is keyed by the day and by the thing that is short. Two shortages on one day with the same key would favour the same claimants in both.

- The remainder that a division starts with is one draw for the division. It is keyed by the identifier of the place where the thing is short, the day and the purpose. Where several things may be short at one place, as goods are at a market, the counter is the position of the good. Otherwise it is 0.
- A lot is one draw for each claimant. It is keyed by the claimant's identifier, the day and the purpose. When a run is [filled](run-state.md#draws), it is keyed as the other draws made then are, by the text identifier of the claimant's home. Where claims of one kind are settled apart on the same day, the counter tells them apart: it is the number of the kind for [facilities](travel.md#who-is-turned-away), and the identifier of the thing that is short for others, such as the lists of two distributions. Otherwise it is 0.

Each kind of shortage has a purpose of its own.

## What is ordinary and what is a mistake

These are ordinary:

- no claims, or nothing to give out;
- a claimant who seeks nothing, and gets nothing;
- a place without openings, which refuses everyone;
- a claimant without choices, or with a place twice on its list.

These are mistakes in the program, which stop it:

- a negative quantity, to divide or sought;
- a sum of what is sought that does not fit in 64 bits;
- the same claimant twice;
- a choice of a place that does not exist.

## Cost

Both rules first sort the claimants by identifier, which takes little time where they are gathered in that order.

- A division then takes one step for each claimant.
- Giving out places takes one step for each request. A claimant makes one request for each choice down to the one it gets, or for all of them if it gets none.

When places are scarce, claimants with long lists make as many requests as their number multiplied by the length of a list. If the lists grew with the city, the cost would grow with its square, so the caller must limit them to a number of choices that does not. The choices are asked for one at a time, so claimants who would take the same homes can share one list of them.
