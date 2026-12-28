# Carriage

This document specifies how goods travel in a run: from the country to the town, from outside the map to the town, and within it. It says who carries them, how many loads go in a day, how long they are on the road, what it costs and who pays, and what of it is saved.

The rest is elsewhere:

- [Mechanisms](mechanisms.md#m21-carriage-mode) says what a mode of carriage, a route leg and a gateway are, and [the ruleset format](ruleset.md#carriage) what a ruleset gives for each;
- [Travel](travel.md#reading-a-trip) gives the level distance, the length and the levy points between two places in the city;
- [The economy](economy.md) says what is sent, where to, and when goods on a market are sold.

## The three ways that goods travel

- From a rural unit. Its people carry with their own animals, along the unit's [route](upper-layers.md#routes) to its gateway and on through the streets to the market or the store. What the unit sells outside the map goes to the gateway of the way to the outside market.
- From outside the map. The carriers are of the outside world, and bring the goods through the gateway to the market or the store.
- Within the town. Whoever owns the goods moves them on the day.

An owner's store is at its home, its premises or the seat of its actor. A fund whose actor has no seat in the city has no store there, so its goods go to a market. Goods go to and from the [place](travel.md#places) of the building.

## Loads

What an owner sends from one place to one destination on a day travels together, whatever goods it is. Its mass is the [chargeable mass](ruleset.md#goods) of the goods, and it makes as many loads as that mass fills at the load of the mode, rounded up. Animals are carried at their mass as other goods are, unless the ruleset has a mode that drives them.

A unit chooses its mode by the least charge for its load, which is its [tariff](#the-tariff) for the whole way and its [levies](#levies-on-the-way), for each tonne that a full load carries. Of equal ones the first in the ruleset comes first. It can use a mode if:

- every leg of its route is of a kind that the mode uses, and in season;
- the mode reaches the kind of gateway at the end of it;
- there is a way for the mode through the streets;
- it has the animals and other capital for one load at least.

If the first mode cannot take all the loads, the next takes what is left, with the animals that the first has not used. So a village that has all its carts on the road sends porters, if they are worth their charge.

If a unit has several routes, it uses the one with the least charge, and of equal ones the first by identifier.

## The time of a trip

The time out is that of the route's legs and of the streets together, at the mode's speed, as [travel](travel.md#from-distance-to-time) works out a time from a distance: a speed in kilometres a day is for a day of the working minutes of that day. The length of a leg is its level distance. The time of a trip is twice that, since the carrier comes home empty, and the [handling](ruleset.md#carriage) of the load once.

Goods arrive on the day they leave if the time out and the handling fit into the working minutes of that day. Otherwise they arrive a day later for each further day of the same length that they take or begin.

## Carriage from the country

### What waits to go

Two kinds of goods wait in a rural unit:

- What the unit [is sending](economy.md#stocks-for-sale), to the market of the city or to one outside. For each of them, each day adds a day's quantity to what is due to go. The goods stay in the unit's store until they leave. The day's quantity is added at the start of the system of production, before the hours of the loads are set aside. No more leaves than the unit has in store. When the unit next decides what it will send, what was due and has not gone is part of its stock again.
- What belongs to somebody else, such as a share of a harvest that was taken at the field. It lies in a shipment of its owner's at the unit, which has not left. The shipment goes to the owner's store, or to a market if the owner has no store. If the unit [can send nothing](#rural-units-that-can-send-nothing), no share is taken there, and the harvest stays with the unit.

A unit decides to send no good of its own whose price is less than the charge to bring it to the market in a full load, the tariff included, although it pays itself no tariff. For an outside market, the price is that at the gateway, which is less by the [carriage from there](#carriage-from-outside).

### When a load leaves

Full loads leave as soon as they are due. What is left over, which would make only part of a load, leaves:

- for a market that is open every day, or for a gateway, once a week, on the day whose remainder by 7 is that of the unit's identifier;
- for a market with days of its own, on the last day on which it arrives by the next of them;
- for an owner's store, with the last of the goods that wait for it.

A load for a market, or for a gateway, waits if what is in it is worth less there than the tariff and the [levies](#levies-on-the-way) on that load, whoever owns it. A levy for each load weighs more on part of a load than on a full one, so a village with little to sell waits until there is enough to be worth the toll.

When only part of what waits leaves, each good goes in proportion to its mass, so that a cart has some of everything.

### Whose hours

The unit's own people carry, in the order that the ruleset gives for the [claims on a rural unit's hours](ruleset.md#labour-budget): after the herds and the tasks of the crops, and before the recipes on its own produce, its sites, and hire. The most that they give to it in a day is the ruleset's [`fielded`](ruleset.md#kinds-of-leg) share of the minutes that they have left when the crops have had theirs.

In a small unit that share may never come to a whole trip. So once a week, on the day whose remainder by 7 is that of the unit's identifier, it may send one load that the share does not cover, if all the minutes that its people have left then do. That load may be part of one, for any destination, if none is full.

Each load takes the time of the trip from every member of its crew. Anybody in a [labour group](ruleset.md#labour-groups) with a full day's work may be of the crew, whatever occupation the mode names, since the people of a unit have none. The minutes come from those groups in proportion to what each has left.

The hours are set aside in the system of production, before the unit's other work, for the loads that wait at that time, and used in the system of carriage on the same day. Hours that were set aside for a load that then does not leave are idle.

### Whose animals

A load takes the mode's [capital](ruleset.md#carriage) for the time of the trip. A unit has the animals of its herds of that kind, and what it has of the good in its store. If they make up the capital of `n` loads, the loads of that mode in a day are at most `n` times the whole trips that fit into the working minutes of the day. Two carts with a trip of 0.6 of a day make two trips, one each. An animal or a tool that one mode has used that day is not free for another.

The animals are not used up, and eat what the herd eats.

### Too many loads

These limit what leaves on a day, in this order: seasons, bans and closures; animals and hours; what the owner [owes for carriage](#levies-on-the-way); and the [capacity of the gateway](#gateways).

If the hours or the animals are too few for all the loads that wait, the unit and the others whose goods lie there divide the loads by [the rule for a quantity](claims.md#dividing-a-quantity), in whole loads, in proportion to what each has waiting. The rest waits for the next day.

## Carriage from outside

An [import](economy.md#trade-with-the-outside-world) becomes a shipment on the day of the trade. Its [landed cost](economy.md#trade-with-the-outside-world) is worked out for the quantity that is bought, with the levies on the loads that it makes, and the buyer pays all of it on the day but what the outside market's terms leave for later. It comes by the way that the run has from the outside market to the gateway. A way has two kinds of leg, one inward and one outward, since a boat goes down a river and up it at different speeds and costs. An import has the inward kind. Its mode is the one with the least charge among those that use that kind, that reach the kind of gateway, and that can go on through the streets.

The time out is that of the way and of the streets. The carriers need no hours or animals of the city.

An [export](economy.md#trade-with-the-outside-world) goes to the gateway from the owner's store in the town, or from a rural unit as a [load](#carriage-from-the-country) of its people. It is sold there on the day it sets out. The carriers of the outside world take it on from there, and the carriage is taken off the price. Their mode is the one with the least charge among those that use the way's outward kind of leg and that reach the kind of gateway. It may be another than that of the imports by the same way.

If a rural unit's route comes to the gateway of the way, its exports do not pass through the city. If it comes to another, they enter by that one, go through the streets and leave by the gateway of the way.

## Carriage within the town

Goods that somebody in the town sends to a market or to a store there arrive on the day they are sent. They take no hours and no animals, and cost nothing but the [levies](#levies-on-the-way) on their way, which are those of the mode that owes the least for them.

## Gateways

The [capacity of a kind of gateway](ruleset.md#kinds-of-gateway) holds for each gateway of the kind and for each day. The chargeable mass that enters and the mass that leaves count together and on the day on which they set out. What a rural unit hands over there for an outside market counts too, although it does not enter the city. On a day in no season that the kind gives, the gateway is closed.

The loads of the rural units go first. What they leave of the capacity is for imports and for what the town exports. If more of either would pass than there is room for, it is divided by [the rule for a quantity](claims.md#dividing-a-quantity), in whole loads and in proportion to the mass of each owner. What does not pass waits, or for goods from outside is not bought.

Goods that the kind of gateway does not let pass inward are not sent in through it, and those that it does not let pass outward are not sent out through it. The same holds for goods that a closure stops while its condition holds, in its direction and for its outside market. What a rural unit hands over at a gateway for an outside market is held to the rules for outward goods.

## What carriage costs

### The tariff

The tariff of a shipment is the mode's rate for a tonne-kilometre, times the chargeable mass, times the length of the way. The length of a leg is multiplied by the [multiple of its kind](ruleset.md#kinds-of-leg). That of the streets is the length for a tariff, as [travel](travel.md#real-length) gives it. The money is worked out once for a shipment, by the [rounding rule](accounts.md#transfers) of all money, and so is the charge for handling.

The owner of the goods owes it on the day they leave:

- to the account of the unit whose people carry. A unit pays nothing for its own goods;
- to the outside world, for the whole way, when its carriers bring them.

What the owner cannot pay to a unit is a debt, as for the levies below, and the goods go on. So a landlord with grain at a unit and no money still gets the grain. Whoever imports buys only what it can pay to bring.

### Levies on the way

A shipment owes the ruleset's [levies on events](ruleset.md#levies-on-events) for:

- passing the levy points of its way: the works and kinds of leg on its route, and [those in the city](travel.md#levy-points);
- crossing a gateway, inward or outward. What a rural unit sells outside at the gateway that its route comes to crosses none;
- entering a market. What one owner brings to one market in a day is one entry.

A rate for a load is owed for each load of the shipment. A carrier who goes home empty owes nothing.

They are paid on the day the goods leave, to the [payee](economy.md#rents-dues-and-levies) of each levy. What the owner cannot pay is a [debt](economy.md#debts) that is due the same day. Payments come after buying, so a village that has no money pays the toll on its first load out of what the load sells for. Debts for levies on events and for carriage are paid before any other of the debtor's that are due.

An owner that still owes such a debt from an earlier day, and has too little money to pay it, sends to a market only what the market [is short of](economy.md#what-a-market-has-and-is-short-of) after the day's other deliveries. If there are several such owners, that amount is divided among them by [the rule for a quantity](claims.md#dividing-a-quantity). So what is owed does not grow while goods lie unsold: once the market has enough, nothing more of the owner's leaves, and nothing more is charged. When the goods sell, the debt is paid first, and the owner sends as before. It may send to a gateway without this limit, since what goes there is sold on the day.

### What a quote gives

Whoever decides whether to send goods can ask what it would cost from one place to another. The answer has the mode, the days on the way, the tariff and the handling for a tonne, and the levies for a load and for a share of the value. There is no answer if there is no way.

## Losses

A mode with a [loss by distance](ruleset.md#carriage) loses its share of each good for each hundred kilometres, in proportion for less, and rounded down. The loss for the whole way is taken on the day the goods leave, from the owner's account to spoilage, so what is in a shipment is what will arrive. The tariff and the levies are for what leaves.

## The day

The system of carriage works in this order:

- Shipments that arrive today are delivered to their owners' accounts at the market or in their stores. If the market is no longer there, or the owner no longer has a store, the market is chosen again.
- Goods that owners in the town send are moved.
- Loads leave the rural units, for the city and for the gateways. Those that arrive on the same day are delivered at once, and are never a shipment.
- Goods from outside are bought and set out, and exports leave the town and are sold, in what capacity the loads have left of each gateway.

Everything that arrives can be bought on the same day, since buying comes after.

What is on its way to a market, for [what it is short of](economy.md#what-a-market-has-and-is-short-of), is what lies in the shipments bound for it that have left. What waits at a rural unit is not on its way. If it were, a market would count itself supplied by goods that wait for it to be short.

The market for goods that wait at a rural unit is chosen again each day. Shipments that become alike in everything but their goods, because one of them has another market now, are joined.

## What is simplified

- A harvest that a household of the town gathers on land that it works is in its store on the day it is gathered. Its way is part of the labour of gathering. What somebody else has a share of in that harvest is in their store on the same day too, or on a market if they have none, since the unit may have no people to carry it.
- What a rural unit buys in the town goes home on the day on the carts that go home empty. It takes no hours and costs nothing.
- In [the design](../Design.md#the-hinterland), carters of the town take the goods of the country on from the gateway. Here the people of the unit do.
- Those who live by carrying within the town, such as porters, find no work in it.
- Draught animals are taken to be free for carriage on every day, although they also plough.
- A shipment that has left arrives, whatever happens to the way in the meantime.

## What is left out

These have rules in the ruleset format that a run does not apply:

- a change of mode on the way, with handling at each change, relay stations and depots, and so every route that has both land and water or on which a boat's cargo goes on by land;
- capacity that several shippers share on a leg, and the order in which it serves them;
- a trip of more than a day out and back from a rural unit, for which its people would spend a night away;
- modes that drive livestock, currents, official rates, and loss by voyage;
- bans on a mode by place or by hour;
- levies on goods on their way that the carrier pays, that are taken in kind as a share of the goods, or that are owed again at each station, and the compulsory purchase of part of a cargo;
- carriers of the town: carters, porters and boatmen who are hired, with animals of their own;
- [consignments](mechanisms.md#m24-consignment), fleets and carriage that is owed;
- delays and yearly caps at a gateway, and through traffic.

## Rural units that can send nothing

A run gives a [finding](validation.md) for each rural unit that can send nothing to any market, whatever it has. It is a warning, since the rest of the city runs without the unit. The codes are:

- `rural-unit-too-far`: there is a way for some mode, but every one takes more than a day out and back. The numbers are the length of the shortest way in metres, out only, and the greatest length that its mode covers out and back in a day.
- `rural-unit-without-carriers`: there is a way that takes a day or less out and back, but the unit has too few people for the crew of any mode that can go it. The numbers are the people it has with a full day's work and the fewest that it needs.
- `rural-unit-without-way`: the unit has no route, or no mode can take a load along the whole of one and through the streets to a market, as where the route changes from land to water.

The message says that nobody takes a share of the unit's harvest while that is so. The harvest asks the same question on its own day, and does not read the findings.

They are worked out when the first travel tables of a run are ready, since the way through the streets counts, and again whenever the tables are made. They are not part of the run state. A unit that only lacks animals, or whose people have no time to spare, gets no finding, since it may have them later. Nor does one without people, such as the fields of the town, since nothing is sent from it.

## Ways that no mode can use

A run gives a [finding](validation.md) with the code `outside-way-without-mode` for each way to an outside market, inward or outward, by which nothing can be carried in any season. It names the market, the gateway and the direction. It is a warning, since the city may trade by its other ways, and in the other direction by the same one. There is one:

- inward, if no mode uses the way's inward kind of leg, reaches the kind of gateway, and can go on through the streets to a market, as where a way by sea comes to a gate on a road;
- outward, if no mode uses the outward kind of leg and reaches the kind of gateway.

They are worked out with those for the rural units.

## The run state

This is what carriage adds to [the run state](run-state.md), to the digest and to [snapshots](snapshots.md). The number after a column is that of its bytes, and a column that is part of the table's key is marked.

- A kind of identifier for a shipment.
- `shipments`: `shipments.id` 8, key; `shipments.owner` 8; `shipments.from` 8, the rural unit where the goods lie or from which they come, or 0 for the outside world; `shipments.to` 8, the market, or 0 for the owner's own store; `shipments.arrives` 4, one more than the day on which it arrives, or 0 if it has not left. What is in a shipment is in [`placed-stocks`](economy.md#the-run-state).

What a unit is sending, and what of it is due to go and has not left, is in [`sending`](economy.md#the-run-state). A load of a rural unit arrives on the day it sets out, so what a unit exports is never in a shipment.

An owner has at most one shipment that has not left in each unit for each destination, and what is added later joins it.

Nothing else is saved. The loads of the day, the modes, the charges and what is on its way to each market are worked out from the rest.

## Cost

Carriage has 5 ms a day at the ceiling ([Design](../Design.md), "The allocation"). Its work is in proportion to what moves on the day:

- The way from each gateway to each market is read from the travel tables once a day for each mode, and not for each unit.
- A unit has at most its full loads and one part of a load to each market in a day, whatever number of goods is in them.
- The shipments that arrive on a day are found by an index of the days, which is made again when a run is loaded.

A row of `shipments` has 36 bytes, and about 90 with its index and its account. Ten thousand of them, one for each rural unit of the ceiling, take under 1 MB of the 64 MB that the design allots to establishments, stocks and shipments.
