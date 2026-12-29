# The economy

This document specifies how money and goods go round in a run: work, production, wages, markets, prices, debts and rents, and what they need from the country, from carriage and from trade with the outside world. It gives the order in which these happen within a day, names every payment and every movement of goods, and lists what they add to the run state.

The rules themselves are elsewhere, and are not repeated here:

- [Mechanisms](mechanisms.md) says what each mechanism does, and [the ruleset format](ruleset.md) what a ruleset gives for it;
- [What a household needs](needs.md) gives the needs and the goods that fill them, and [Population](population.md) says how a household eats;
- [Accounts](accounts.md) specifies the accounts and the transfers, and [Competing claims](claims.md) how a quantity is divided when there is too little of it;
- [The simulation step](simulation-step.md) specifies days, weeks and the order of the systems.

How goods travel is specified in [Carriage](carriage.md). This one says only [what the economy needs from carriage](#carriage).

## The circuit

Money goes round in this way:

- Establishments pay wages to the households of those who work there, and pass what they earn beyond that to whoever runs them. Those who work land hire hands for it by the day.
- Households buy food, fuel and wares on the markets, and pay rent and dues to those they hold their homes and land from.
- Funds receive rents, dues and levies, and spend them on the institutional households they keep, on wages and on upkeep. Those who hold buildings pay for their upkeep too.
- Rural units sell their surplus on the markets, buy the city's goods there, and pay rents and dues.
- The outside world sells goods to the city and buys goods from it, at a gateway, and receives and sends payments for which nothing is given.

A holder without money buys nothing, and nobody lends to it. A household that runs out goes [hungry](population.md#going-short), and what it owes stands as [arrears](#what-is-not-paid). Neither leads to anything further here.

## Where goods lie

An owner has its own account, which holds its money and the goods in its own store. Goods that it has elsewhere are in accounts of the same owner that are addressed by the owner and the place. There are two kinds of place:

- a market;
- a shipment, which is on its way or waits at a rural unit to leave.

An account at a place holds goods and no money. What is paid for them goes to the owner's own account. It is opened when goods first come to it, and closed when the last of them has gone. For the totals it is of the same kind as its owner's own account.

Moving goods between two accounts of one owner is a transfer of its own category, [stocking](#the-categories), and not a sale.

A rural unit has one account, for all its households together. This is what the stockholding rules mean by the owner of what they [hold together](ruleset.md#stockholding-rules).

## Markets

### Where they are

A market is a row of the run, held at a building or on open ground, and has a [form](ruleset.md#forms-of-market). A form may have [`places`](ruleset.md#forms-of-market), the kinds of work at which a market of the form is held, such as a market hall or a market place. Every such work of the city that is standing when the run starts is a market, so a town with both a hall and a place of one form has two markets. A kind of work is among the places of one form at most. A run holds no market of a form without places.

A market is open every day, or on the days of its form's mark. A shop or workshop is not a market: what it makes is sold on the market.

### Whose market is whose

- A buyer in the city has one market for each group of goods. [Travel](travel.md#markets) chooses it.
- An owner in the city sells a good at the market that it would buy the good's group at.
- What comes through a gateway is sold at the market of the group with the shortest way for carts from the gateway.
- An owner to whom a form's [sale-only rule or compulsion](ruleset.md#forms-of-market) applies chooses among the markets of that form only. If the rules of several forms apply to it for one good, it may sell the good at a market of any of them.

An establishment and a fund are where their premises and their actor's seat are. A fund without a seat in the city uses the market with the lowest identifier of those that sell the group. When the demand of the weeks before a run is worked out, so does a household without a home.

If no market sells a group, its goods are neither bought nor sold in the city.

### What a market has and is short of

For each good, a market has:

- its stock, which is what lies there of all owners together;
- what is on its way there, which is what lies in shipments bound for it that have left;
- its usual demand for a day, which is what buyers sought there over the last four completed weeks of the run, divided by 28;
- its level, which is what it should have: its usual demand for a number of days. These are the `days` of the good's [market rule](ruleset.md#price-rules), or of the section's rule if the good's price has none, but no fewer than from one opening of the market to the next. These are the days from the last opening, on that day or before it, to the next after it. If there is not one within a year each way, the days of the rule count alone.

A market is short by its level less its stock and what is on its way.

What buyers sought counts whether they got it or not, and also where the market had none, since otherwise nobody would begin to make or bring a good that has run out. It is:

- for a household's need, as much of the good that it would [ask for](#what-a-household-asks-for) if the market had every good as it could pay for. If it gets less than that, what it would ask for of the next good in its place counts as well, whether the market has any or not. So when wine runs out, beer is sought, and taverns brew it.
- for the goods that a ladder gives by the year, what is due;
- for an establishment, the inputs of [the work of a day](#what-an-establishment-asks-for), once for each day, and not its orders. An order that is not met is made again at the next visit, and counting it each time would count the same need twice.

What a household asks for to fill its store is not counted, since it is not used at that rate. When a run starts, the four weeks before it are taken to have had the demand of the needs, the goods of a year and the inputs from which [the opening stocks of the establishments](run-state.md#establishments-1) are worked out, but for all of them and not only for what the town makes. For each need it is the demand for the good that the household prefers. An establishment needs from others the inputs that it does not make, for the part of its share that it has time for. The goods of a year are spread over 365 days. Each of the four weeks has the same demand, but for a thousandth of a unit or an item here and there, so that the four together are rounded up once. The demand of the week in which the run starts is nothing yet.

### Bringing goods to a market

Whoever sells on a market, from the city, the country or outside, does so in one way, in the system of carriage:

- The goods go from the owner's store, or from its shipment on arrival, to its account at the market, as stocking. They stay the owner's.
- They are for sale from that moment. What reaches a market on a day on which it is open can be bought there that day.
- Unsold goods stay on the market. Nothing takes them back, and a market has room for all that comes.
- When some are sold, the money goes to the owner's own account on the same day. The owner can spend it from the next day.

So a seller needs to know of a market what it is short of, on which days it is open, and which groups it sells. It needs no answer about its own goods, whose owner and place say where they are.

## A day

Money or goods that one system moves can be used by those after it on the same day, and by those before it on the next. Within a system, a holder can use only what it had when the system began. What it receives in the course of a system is not spent until a later one, so the order in which holders are visited has no effect.

In the [order of the systems](simulation-step.md#the-order-of-the-systems), each does this for the economy:

- Calendar: finds the [marks](ruleset.md#marks) of the day, and so which markets are open and what falls due. Enters rents, dues and levies that fall due today in the ledger.
- Monthly work: rural units eat, keep back seed, decide the work on their own produce and at their sites, and set the rate at which they send their surplus. A unit whose people are all under a bond passes on its surplus. Funds pay for the support of the institutional households they keep. Every 28 days from day 0, funds and the holders of buildings all order the upkeep of the next 28 days.
- Weekly work: each establishment whose day it is reckons its working capital and passes on its surplus. Then each household whose day it is takes its markets, allots its hours, decides how much work to do on its own produce, takes back what it needs from the establishments that it runs, and decides what it will sell in the week.
- Production: everyone who needs hands for the day [calls them](#who-is-called), and then establishments make goods and do the upkeep that is ordered, and the land and its produce are worked. It reads the hours of the weekly work, the inputs that were in store at the end of the day before, and the stock of the markets as it was then. It enters the wages of the day in the ledger.
- Carriage: shipments arrive at markets and stores, and new ones leave. What was made today goes to market. Imports are bought, and set out the same day, and exports are sold.
- Buying: buyers ask, the markets are settled, and prices are set for the next day. It reads today's deliveries, and the prices that were set the day before.
- Consumption: households eat, from what they have after buying.
- Payments: debts that are due are paid.

It follows that:

- goods made or delivered today can be bought today and eaten today;
- inputs bought or delivered today are used from tomorrow;
- a surplus that is passed on today can be spent by the operator today, since weekly work comes before buying;
- wages and rents paid today can be spent from tomorrow, since payments come after buying;
- one price holds for a good throughout a day, for whoever buys, sells, makes or sends it.

## Hours

At its weekly work a household says how many minutes a day each of its people with a [job](run-state.md#jobs) can work there until its next weekly work. That is the working day, less the household's claims that come [before work for an establishment](ruleset.md#labour-budget). The hours until its first weekly work are allotted in the same way when the run is filled.

A working day is the [daylight](ruleset.md#working-time) less the ruleset's allowance for the season. Both are those of the day of the weekly work, or for the hours that are allotted when the run is filled, of day 0. For work on land, which has no job, they are those of the day itself.

An establishment of a kind that may work [after dark](ruleset.md#working-time) has at least 12 hours a day in place of the daylight, less the same allowance. So a bakery makes as much bread in December as in March.

On the days of a stoppage that binds the establishment or the occupation, the minutes that the stoppage cuts are taken off, and then the share that it gives is withdrawn from the rest, rounded down. If several stoppages bind somebody on one day, the one that takes most counts.

The hours of people without jobs go to the household's own land and to [hire for the land of others](#work-on-land), and the rest are idle. Labour is conserved: the hours of each labour group of a household are those used in each way and those left idle.

### Work at home

Whoever works land works its own produce, by the recipes of a household and those of a rural unit, as threshing makes grain from sheaves and fermenting makes wine from must. A household that receives produce as rent does the same. The good that is used goes to the production account and what is made comes from it.

A household decides at its weekly work, and a rural unit at its monthly work, how much of each recipe it will work a day until the next. That is what makes, by then, what it will use and what it has decided to sell in the time after that. So what is made in one week or month is used or sold in the next.

Baking from its own grain is part of eating ([Population](population.md#what-is-eaten)).

### Work on land

Who works the land of a rural unit depends on the unit:

- If it has no households but has people under a bond, as an estate has, they work it for their [masters](upper-layers.md#rural-units). If the unit is held whole, its holder is their master, and what a household of the city holds there with nothing held of it is a tenant's. The tenant works that as its own land, and the people under the bond work the rest. If the unit is not held whole, those who hold its land are the masters, and the people under the bond work all of it.
- Otherwise a household of the city works what it holds there with nothing held of it, as its own land, and the unit's households work the rest. So a tenant works the land and not the owner, and the fields of the town, a unit without people, are worked by the smallholders who hold them.

Herds and sites are worked by the same rule as crops, by whoever works the land that they are on.

The people of a rural unit do the unit's work in the order that the ruleset's [`rural`](ruleset.md#labour-budget) gives. Without one it is this:

- labour that is owed, which is [not in the ledger yet](#what-is-simplified);
- crops: first the herds, each day a day's part of the year's labour, and then the tasks, those whose dates end first before the others, with what is left of a task spread evenly over the days left;
- carriage of the unit's goods, up to the share of its labour that its route allows;
- craft: first the recipes on the unit's own produce, and then the [sites](#sites);
- hire outside the unit, for which nobody calls here.

A household of the city follows the order of its own [claims](ruleset.md#labour-budget), with the people who have no job. The recipes for its own use are a claim apart. The herds, the tasks, the recipes on produce that it sells and the sites are all in the claim of its holding, in that order.

A stoppage takes nothing from the care of the herds, which goes on every day.

On each day the people of a household do this work one after another, in the order of their identifiers, until it is covered. Somebody who has any of it to do on a day cannot be [called](#who-is-called) by anybody else that day.

The herds that a ruleset keeps on one kind of land have equal parts of the grazed area of it that somebody works, since the [stocking](ruleset.md#herds) of each is what the land carries of that animal alone. The grazed area is the share of the land's courses that is grazing. So 80 hectares of pasture with cattle at 1 to the hectare and sheep at 6 carry 40 cattle and 240 sheep. The animals are whole, rounded down.

If a herd gets less labour than it takes, it yields less in proportion. Where a yield is of whole items, such as calves, and comes to a part of one, whether that part counts as one is a draw with the part as its chance, keyed by the worker, the herd and the day. What is not done of a task by the end of its dates is left, and the area that is carried through it is less in proportion. Seed is taken on the first day of sowing, and the area is no more than it covers. The harvest comes in all at once, on the last day of the crop's harvest, once the last tasks are counted.

A crop that is in the ground on day 0 starts with the whole of its area, as if every task whose dates had ended was done. A task whose dates have begun starts with as much of its labour done as the days that have passed are of its dates. So the first vintage after a start in July is a full one.

The labour of a crop's task is given by labour group and names no occupation. The ruleset's [`field_work`](ruleset.md#labour-budget) gives the term of hire on which hands are hired for it, and so their occupation and their pay. Whoever works the land calls hands by the day for a task if their own people cannot finish it in the days left. They call as many as the time that is short takes over those days, rounded up, and no more than they could pay with what they have [to spare](#what-can-be-spared). They call nobody if the ruleset has no `field_work`, or if the way from the land to the city is longer than its distance. In the season of the ruleset's harvest work, they call no more in all than its share of the people of the occupation, and none from beyond its distance.

### Sites

Land that is a [site](ruleset.md#kinds-of-land), such as a wood or a quarry, has no dates. At its monthly work a unit or a household decides how many batches a day to work until the next at the sites on the land that it works. That is as many as make up these, divided by 28, and no more than the capacity of that land:

- what its own people will use of the good;
- its share of what the markets are short of, and of their usual demand for 28 days. The shares are in proportion to the capacity of the sites of all who work a recipe with that good, and what each has in store counts towards its share.

Its own people of the occupation do the work first, and then the others without a job, since a site needs only labour. If their time does not cover the day's batches, it calls hands of the recipe's occupation by the day, at their term of hire. It calls as many as the rest of the time takes, rounded up, if what they would make is worth no less than their pay, and no more than it can pay for. What a site yields in a day is in proportion to the time worked, so that no batch is left half done.

## Production

### What an establishment makes

An establishment works the [recipes](ruleset.md#recipes) of its kind that count for its [opening stock](run-state.md#establishments-1), in their seasons. A custom recipe is not worked, and nor is one whose first output is a flow good, since that cannot be kept in a store or sent to a market. A batch in hand waits for the next season of its recipe. An establishment with no recipe of its own makes nothing, uses no labour and pays no wages for making goods.

It makes a good that it sells until it has its share of the market's level, counting what it has on the market, on the way there and in its own store. The shares are equal among the establishments of the city that sell the good at that market, have an operator, and have somebody in each occupation that a recipe for the good takes. A recipe counts on the days on which it is in season, and an establishment has one share of a good however many of its recipes make it. A share is rounded up. The level is many days' demand, and sales are divided by stock. So when one maker falls behind, the others sell more, and make good in a day or two what they sold.

- A good that it uses in another of its recipes is made as that recipe needs it. The recipes are worked from the first inputs to the last goods, so flour that is milled today is baked today. Recipes that need nothing of each other are in the ruleset's order. If some make their inputs from one another in a circle, the first of them in the ruleset goes first, after whatever else makes an input for them.
- If several of its recipes make the same good, each is worked for an equal part of it, among those that it has the inputs for. It has them for a recipe if a batch is in hand, or if its store has enough of each for one batch or it can make the input that day.
- A by-product goes to market with the rest, and is not a reason to work a recipe.
- It calls a hand hired by the day or the piece only if what that hand would make is worth no less, at the day's prices, than its inputs and the hand's pay. A hand who is hired by the day costs a whole day, however little there is to do. One who is hired by the piece costs their pay for as much of a batch as they would do. Where a recipe takes several occupations, what it adds to the worth of its inputs is divided among them by their minutes.

### A batch

A batch is whole. Its inputs are taken from the establishment's store when it is begun and go to the production account. Its outputs come from there when it is finished. A flow good among the inputs is taken as had, and nothing moves for it.

A batch may take longer than the hands have in a day, as the firing of a kiln does. The establishment then has it in hand, with a row that keeps how much of it is done, and the work goes on the next day. It has one batch of a recipe in hand at most.

If the hands have too little time for all that is wanted, each recipe gets less of it in one proportion, which is the pace of the day: the least, over the occupations, of the time that there is to the time that their part would take. What is done of a batch is rounded up to a millionth. If there is too little of an input, the recipes that use it take it in the order in which they are worked.

What an establishment works on a day is settled before anybody is called:

- It makes no more of an input for one of its own recipes than that recipe can use with what is in store of the inputs that are not made here. So a bakery with the wood for one baking mills the flour for one.
- No more hands are called than can work at the pace of the day. At a lower pace a hand has less to do and may no longer be worth their pay, so the pace is lowered until every occupation has the hands for it.
- If an occupation has nobody who can work, because they have no time or because what they would make is not worth their pay, the recipes that take it are left out that day, and so is what would be made for them. The rest is settled again without them.
- A recipe that can neither go on with a batch nor begin one at that pace, because an earlier recipe does not finish its input that day, is left out as well. What is made for it is still made, with the time that it leaves.

### Who is called

The hands work in this order, until the day's work is covered: first those who are not hired, then those hired for a term, and then those hired by the day or the piece. Those hired by the day take turns: the one who has gone longest without being called comes first, then the lowest identifier. A person who is called works the whole day, is paid for all of it, and is not called by anybody else that day. Somebody on a [retainer](ruleset.md#terms-of-hire) comes only on a summons, so they are not one of the hands, and do not count as somebody in their occupation there.

People of the city without a job may be called by several employers: households and rural units for their land, and a builders' yard for an occupation in which it has no post. So the calls of a day are gathered before any work is done, and settled for each occupation by itself:

- Each employer says how many people it calls.
- If there are enough, each gets that many. If not, those that there are are divided among the employers by [the rule for a quantity](claims.md#dividing-a-quantity), in whole people. The remainder that it starts with is one draw, keyed by the day and by the position of the occupation in the ruleset.
- The people are taken in their turn, and the employers in the order of their identifiers. The first people go to the first employer, up to its number, and the next to the one after it.

Those who may be called for an occupation are the people who follow it, and after them those who follow none, if they are in one of its [labour groups](ruleset.md#occupations) and no [status](ruleset.md#statuses) of theirs closes it. Nobody under a [bond](ruleset.md#bonds) is called.

Somebody whom a stoppage binds that day with all of their labour is not among those who may be called, and nor is somebody who is needed that day for the [land](#work-on-land) that their own household works.

An establishment whose wages are in arrears calls nobody who is hired by the day or the piece until they are paid. The same holds for whoever hires for their land.

### Upkeep

An establishment with posts for builders does the upkeep that is [ordered](#what-upkeep-costs). An order is so many days of work of each occupation, and so much of each material. The orders are shared equally among the city's establishments that have a post in one of the occupations, and each does its orders together, one occupation at a time:

- It adds up the days of work of the occupation in all its orders, and spreads the sum evenly: by the end of each day of the 28, as much of it is to be done as the days that have passed are of the 28, in whole days of work, rounded up. It calls the hands that this takes. So with 60 days' work in all it calls three hands on some days and two on others, however many orders they are for, and what was missed on one day is made up on the next.
- The hands work on the orders in turn, by the identifier of whoever gave each and then by the ruleset's order of the kinds of work, and go from one to the next within a day. So one day's work may be for several orders, and each pays for its part. If the last day of all is not filled, the last order pays for the whole of it.
- For an occupation in which it has no post, such as the labourers who carry for the builders, it calls people of the city [without a job](#who-is-called).
- It does only as much of a day's work as whoever gave the order can pay for that day, with the materials and the pay of whoever runs the work, and calls hands for no more. If they have orders at several establishments, their money is divided among them in proportion to what the day's work at each would cost. An order that cannot be paid for is passed over for the day. So nothing is left owing for upkeep.
- It uses the materials in proportion to the work, from its own store. It asks for them on the market as for the inputs of a recipe. Without them the work waits.
- Whoever gave the order pays for the materials at the day's price, and for the work at the rate of hire, on the day on which they are used and done, whether the hands are hired or not.
- For every ten days of that work, whoever gave the order also pays for a day of the person who runs it, whose post only the operator's household fills. The pay is by the [term of hire](ruleset.md#terms-of-hire) of their occupation, or nothing if it has none. A part of ten days counts as that part of a day. The money goes to the establishment, and reaches the operator with its [surplus](#the-surplus-of-an-establishment).

An order lasts 28 days. What is left of it when the next is given lapses, and the money for it stays with whoever gave it.

## Wages

A day's work adds to the wage that the establishment owes the worker's household, by the [term of hire](ruleset.md#terms-of-hire) and its rate for the season and the kind of settlement:

- hired by the day, a day's pay for each day called;
- hired by the piece, the pay for a batch for each batch finished, divided among those of the occupation who worked that day;
- hired for a term, a day's pay for each day of the term, called or not.

What is owed for work by the day or the piece falls due on the last day of the establishment's week, which begins with its weekly work. For work on land it is that of the household or the unit, counted from its weekly or monthly work. It is therefore paid before the surplus is reckoned. What is owed for a term falls due on the next day of pay that the term gives after the day worked, or at the end of the term if it gives none. Pay in a good is owed and paid in that good. The base units left when the pay for a batch is divided go one each to the first of those who worked. An establishment that nobody runs owes no wages.

- An advance, a premium, deductions, the share paid short and a legal maximum are not applied.
- The whole pay is owed in what its terms are stated in, whatever parts they divide it into. Pay stated in a reckoning unit is not paid.
- Pay that the employer holds until the worker leaves is paid as it would be if they did not.
- The pay of a servant or an apprentice who lives in the employer's household is not paid, since the household of their own that it would go to is not known. Their keep is what they eat there.
- The pay of a person under a bond who is hired out goes to the household where they live. A run keeps no other master.

## The surplus of an establishment

At its weekly work an establishment keeps back its working capital and passes on the rest of its money to its operator ([M13](mechanisms.md#m13-recipe)):

- Working capital is the cost, at the day's prices and rates of hire, of the inputs and wages of the number of weeks that its kind gives.
- A week's work is what would meet its share of the usual demand for a week, whatever it made in the last one, or as much of that as its hands have time for in the hours that they were last allotted. It is counted in whole batches of the recipes that are in season, with those that make its own inputs. For an establishment that does upkeep, it is a week of what is ordered. For a [merchant](#trade-with-the-outside-world), it is what its share of the usual demand for a week costs to bring in.
- Whoever is hired by the day or for a term counts for all seven days of a week, whatever there is to do, and whoever is hired by the piece for an equal share of the batches that take their occupation. So a builders' yard keeps the wages of all its hands for its number of weeks, even in a week in which nothing is ordered. Only pay in money counts, as in the [working capital that a run starts with](run-state.md#establishments-1), and nobody who lives with the employer does, since [they are not paid](#wages).
- An input counts only if its market has some or has some on the way, or if the establishment brings it in itself. A smith who can get no iron keeps no money for it.
- What is in store of an input counts towards it at the day's prices, up to what those weeks use of it. Wages owed are taken off its money first.
- An operator that is an actor receives it in the fund whose [revenues](ruleset.md#funds) name the kind of establishment, or in its first fund if none does.

An establishment that has less than its working capital passes on nothing, and its operator puts in what is missing, as far as they have [money to spare](#what-can-be-spared). If an operator runs several that lack something and cannot make it all up, each gets a part in proportion to what it lacks. This is how a workshop that starts with nothing, or has lost its money, gets its first inputs.

At its own weekly work, a household that cannot pay for its protected needs until its next visit to its market takes what is missing out of the establishments that it runs. It takes from all that they have beyond the wages that they owe, their working capital included, in proportion to what each has.

An establishment that nobody runs keeps everything and is given nothing.

A rural unit whose people are all under a bond, such as an estate that slaves work, is treated as an establishment of their masters. At its monthly work it keeps back the money for what its people and its land will need for 28 days, with the wages it will owe, and passes on the rest. If there are several masters, each gets a part in proportion to the area that makes them one.

### What can be spared

What a household can spare is its money less two things:

- what it [sets aside](#what-a-household-asks-for) for debts, up to the end of the next 28 days;
- the [cost](#the-cost-of-needs) of its needs for 28 days from the day itself, up to the rung to which its ladder protects consumption, or of all its needs if the ladder protects none. What its ladder gives by the year is not among them.

A fund can spare what it has beyond what it owes. A rural unit can spare what it has beyond what it owes and beyond the cost of what its people must buy for 28 days. An establishment has nothing to spare for others.

### The cost of needs

What a household's needs cost for a number of days is worked out in this way:

- What its store holds fills them first, in the way in which it is [eaten](population.md#what-is-eaten). It fills all of the needs in their order, even if only the cost of the protected ones is asked for, so one that is not protected can leave less for those after it. The seed of its next sowing doesn't count, since a household eats that only when it can get nothing else.
- What the household owes in goods, due or not, doesn't count as in its store when it works out what it can spare. When it pays debts, what it pays in goods is settled first, and only that comes off its store.
- What is left of a need is priced as the good that the household prefers, of those that some market in the city sells and that are not forbidden to it on the day. The quantity of each good is rounded up once, and costs the price of the day. A need for which there is no such good costs nothing.
- If the cost is for the time to a visit to its market, and the markets that sell what it prefers have different days, the visit that comes last counts. The next day on which a market opens is looked for on 366 days. If there is none among them, the visit is taken to be on the day after them, and no later one is looked for.

## Buying

### When

A buyer goes to a market that opens every day once in 7 days, on the day of its weekly work. It goes to one with days of its own on each of them. When it goes, it buys what will last from that day to the day before its next visit.

On day 0 every market is open, whatever its days, and every buyer goes to each of its markets. It buys what will last to the day before its next visit there: its first weekly work after day 0 for a market that opens every day, and the next day on which it opens for any other.

### What a household asks for

The money it can spend is what it has, less what it sets aside for debts:

- what it owes already, whether due or not;
- for each rent or due that is to come, the part of it for the time to the household's next visit, counted from the last date on which it fell due, or from day 0 if that is later.

If the household's [ladder](ruleset.md#ladders-of-wants) protects consumption up to a rung, the needs up to that rung are bought out of all its money, and only those above it out of what is left after setting aside.

It goes through its [needs](needs.md) in their order. For each, it works out what it will use until its next visit, and takes off what its own stock fills. For the rest it asks for the good that [M11](mechanisms.md#m11-need) gives, among those that its market has any of. If no such good is cheap enough, it asks for as much of the cheapest as its money buys. A need that it has only on the days of a mark counts for the days of the mark until its next visit, and a good forbidden on some of the days counts for the others.

Then, while it has money, it asks for:

- the goods that its ladder gives by the year, such as shoes, in the ladder's order. The year's quantity is spread evenly over the days, from a day that depends on the household's identifier, so that a whole pair comes due at some visits and none at the rest. They are taken as used up on the day they are bought. What it cannot buy when it is due it goes without.
- more of the goods that fill its needs, up to the store that a household of its class [starts with](run-state.md#households-1).

An institutional household asks for its rations in the same way, and has no ladder. A rung for a flow good is passed over, and so is one that is not for a good, such as a gift, a dependant, a step of dwelling or a holding.

### What an establishment asks for

An establishment asks for the inputs of its recipes that it does not make itself, and for the materials of the upkeep that is ordered from it. The work of a day is what meets its share of the usual demand for a day. It asks for enough for the work of each day until its next visit and for 7 days after it, less what it has and what is on its way to its store. What the market has comes first for a good that it may [import](#trade-with-the-outside-world) too. If its money is too little for all of it, after the wages that it owes, it asks for less of everything in one proportion. A fund asks for what its stockholding rules and its charges have it buy.

### Settling a market

All the buyers of the day ask first, and then each market is settled, good by good:

- If there is enough of a good, all get what they asked for. If not, it is divided by [the rule for a quantity](claims.md#dividing-a-quantity). A whole good is divided in whole items.
- Each buyer pays the price times what it got, rounded once.
- What was sold is taken from the owners who have the good there in proportion to their stock, by the same rule, and the sum of what the buyers paid is divided among them in proportion to what each sold.

A household that got less than it asked for of one good then asks for the next that fills the need, as long as there is any left there and it has money, and the markets are settled once more. There is no third time.

A day's sales of a good at a market are entered as one movement, with many buyers and many owners. It is refused as a whole if what the buyers get is not what the owners give, or if what the buyers pay is not what the owners receive. The [totals](accounts.md#totals) are the same as if each owner had sold to each buyer.

An owner who buys its own good on a market moves it and no money, as [the accounts](accounts.md#transfers) give it, so it needs no money for that part. Its share of what was sold is worked out first, and what it asked for from its own share is taken from it.

## Prices

There is one price for each good in the city, and it is the [reference price](ruleset.md#price-rules) of the good throughout the run, whatever rule the ruleset gives it. That of the money good, which has no price rule, is its [par](ruleset.md#the-money-good).

### Prices that move

This part is separate from the rest, and is not needed for any of it. With it, a run starts with the reference prices, and when buying ends the prices for the next day are set by the rule that the ruleset gives each good ([M18](mechanisms.md#m18-price-rule)), and by nothing else:

- The demand is the usual demand of all the markets together.
- The supply is what the city's owners would sell: what lies on markets, what is on its way to them or waits at a rural unit to go there, what makers have in store of the goods they sell, and what households, funds and rural units have beyond what they [keep for themselves](ruleset.md#stockholding-rules). What a buyer has in store for its own use is not supply, as its use is not demand.
- A good counts as one that a crop yields if a crop does, or if a recipe worked in a household or a rural unit makes it from such a good without another input. So threshed grain and new wine have the days to the harvest as their target, as sheaves and must have. The stock of the first good counts as supply of the second, at the rate of the recipe.
- A derived price follows from the prices of its inputs on the same evening.

A good of which more is made than the city can use needs somebody who may export it before its price may move. Otherwise its price falls towards nothing, and those who live by it cannot pay their rents.

## Stocks for sale

Those who get a good otherwise than by buying it are households with land, funds that receive dues in kind, and rural units. They sell by [the stockholding rules](ruleset.md#stockholding-rules). Each says at its weekly work, and a rural unit at its monthly work, how much it will send to market until the next, by the paced release at the day's price. The goods go in equal parts on the days until then.

A rule with `export` lets the owner sell to an outside market as well:

- The city comes first. It wants what its market is short of, and the market's usual demand for the days until the owner's next such work, less what those without such a rule let go in that time.
- The owners with such a rule divide that among them in proportion to what each lets go in the time. For the others this is what they send a day, to the city and outside together.
- What an owner lets go beyond its share is sent outside, to the outside market that returns the most after the carriage and the duties. If none returns anything, it is sent to the city's market too.

This holds whether the outside market pays more than the city or less. Only where [prices move](#prices-that-move) is all that the owner lets go sent outside while that returns more than the city's price, since the city's price then rises to keep the good.

So wine beyond what the city drinks is sold outside, at a lower price than in the city, and does not pile up on the market.

## Debts

### The ledger

The ledger has a row for each debt ([M7](mechanisms.md#m7-obligation)):

- the debtor and the creditor, each the holder of an [account](accounts.md#the-accounts) or the outside world;
- the cause: a wage, a rent, a levy, the rest of a price in outside trade, or carriage;
- which wage, rent, levy, outside market or mode of carriage of the ruleset it is;
- money or the good in which it is owed, which is not a [flow good](ruleset.md#flow-goods);
- the day on which it falls due;
- the amount left to pay.

Debts that are the same in all but the amount are one row. A row has no identifier, since the rest of it tells it apart from every other. One whose amount comes to nothing is removed. The ledger is no part of the [accounts](accounts.md#debts), and entering a debt moves nothing.

An actor owes and is owed through its [funds](ruleset.md#funds). The fund is chosen when the debt is entered: the one with the revenue or the charge, or the first if none has it. An actor without funds is the outside world, as in the [accounts](accounts.md#the-accounts).

A wage is entered as it is earned. A rent, due or levy is entered on its date, with the holder of that day as the debtor. The rest of an outside price is entered on the day of the trade.

### When a debt is paid

A debt is paid in the payments of the day on which it falls due. What is left over then is tried again on each day of the debtor's weekly work, or for a rural unit once a week, on the day whose remainder by 7 is that of its identifier. A debtor pays what it can, up to this:

- an establishment, a fund or a rural unit, all that it has;
- a household whose ladder protects consumption, what it has beyond the [cost](#the-cost-of-needs) of the protected needs from the next day to the day before the visit to its market after the next one, since what it buys at the next visit has to last until then;
- any other household, all that it has;
- a debt in a good, what the debtor has of the good in its own store.

If that is not enough for all the debts that are due, those of one cause are paid before those of the next: levies on events and carriage first, then wages, and then the others in the opposite order to that in which the household's [recourse list](ruleset.md#recourse) lets them go unpaid. If no list says, the order is rents, levies and then trade. Within a cause, the debts that fell due first are paid first, and those of the same day in proportion to their amounts. Each part is rounded down, and the units that this leaves go one each to the parts that lost most by it, or among equals to the first in the ledger.

A creditor receives the payment in its own account.

### What is not paid

What is left of a debt after its day is in arrears. It is joined to what the debtor already owes the same creditor in arrears for the same wage, rent, levy, outside market or mode of carriage and in the same good or in money, under the earliest day. So arrears for one thing take one row however long they last, and keep their place before the debts that fell due later.

Arrears have no charge, no end and no effect but these. An establishment, or whoever works land, calls [no more hands](#who-is-called) while wages that it owes are in arrears. A household [sets aside](#what-a-household-asks-for) what it owes, so that it gives up what is above its protected needs. Nobody is put out of a home, no pledge is taken, no business closes and nobody leaves the city. A run reports the arrears by cause and by kind of debtor.

If a debtor or a creditor ends, the rule that ends it says who has the debt.

## Rents, dues and levies

Rents and dues follow from the holdings, their tenures and [the levies](ruleset.md#dues) that are for them. On each date that a due gives, the holder of each holding owes the amount for the term. It goes to the superior, or to whomever the due names. A term that began before day 0 counts from day 0, so the first payment is the part of it for the days since then. That holds for every sum that is owed for a time, a levy by the year among them, and not for a share of a harvest or of receipts.

- Rent for a dwelling, a sum for a holding, and a sum for its area are worked out from the holding.
- A share of the holder's receipts, as in a head lease, is of what the holder was paid in rent for what is held of it since the last such date. It is entered on the day after the others, when they have been paid.
- A share of a harvest is taken at the field when the harvest comes in, and is no debt. It goes from the production account to whoever takes the share, in a shipment of theirs that waits at the unit to be carried to their store, or to a market if they have none. If the unit [can send nothing](carriage.md#rural-units-that-can-send-nothing), no share is taken and the harvest stays with it. What a household of the city gathers from land that it works itself is in its store on the same day, and what others have a share of in it is in theirs, or on a market if they have none.
- Rent by the night is due each day.
- What is owed by the households of a rural unit is owed by the unit.

Other levies follow in the same way from their base and dates. One on an [event](ruleset.md#levies-on-events), such as a toll or a duty on what enters a market, is paid at the event, and only what is left of it is entered as a debt. The charge for carriage by the people of a rural unit is paid in the same way. What the payer cannot pay is due the same day, and the goods go on. Since payments come after buying, a village that has no money pays the toll on its first load out of what the load sells for. What one owner brings to one market in a day is one entry.

If the actor to be paid is seated outside the map, the outside world's account receives the money.

### What funds pay

A fund's year begins on day 0 and on each anniversary of its date. It pays every 28 days, from day 0. Its charges are met in its order, as far as its money goes. The part of a yearly amount for 28 days, here and for upkeep, is 28 of its 365¼ days. For each 28 days a charge pays what it costs, and no more in the year to date than that part of its yearly amount for each time that has come. What it leaves unspent at one time can be spent at a later one of the same year. A charge for a [distribution](ruleset.md#distributions) that opens on an occasion costs nothing until the occasion comes, and a fund does not keep money for it when its year ends.

- A charge that is a share of the fund's revenue takes that of a whole year: what the fund received in the year before, or in its first two years the revenue that is known on day 0. That is a year's rents of the holdings that the fund receives rent from, and a year of the levies and remittances with dates that come to it. The second year takes it too, because rents count from day 0, so what comes in the first year is for part of a year only.
- On those days a fund pays each institutional household that it keeps 28 days of the yearly charge for its support. The household buys its rations with that.
- What is spent on the day of a mark is spent on that day, on the goods that the charge names, in equal sums. If the mark never falls, as a [slot](ruleset.md#marks) without a default does not, it is spent every 28 days.

A fund starts with money for its charges, and [the run state](run-state.md#funds) says for which of them and for how long. With the rents and levies, which make its revenue known on day 0, the charges that are a share of its revenue count too.

The rents that a town receives once a year, for the part of the year since day 0, are worth less than a year's charges when they first come. So a fund that lives on them can pay until they come again only if it starts with money for a whole year.

What is left when the year ends goes by the fund's [surplus rule](ruleset.md#funds). First the fund keeps what its charges will cost until the day on which it next receives a rent, a levy or a remittance with a date, or for a whole year if it receives none. The rule's steps are then carried out in order with the rest:

- A reserve keeps up to its target, and what the fund has kept for its charges counts towards it.
- A step that passes the rest to another fund does so.
- The steps that pay off debt, build, buy, lend or widen charges are not carried out, and the next step has their money.

What no step takes stays in the fund, and a run reports it apart from the reserve.

What a fund cannot pay towards upkeep or support is not a debt. The household has less to eat from, and the work decays.

### What upkeep costs

A [work](ruleset.md#costs-and-keepers) costs so much work and material a year to keep up, with the [pay of whoever runs the work](#upkeep). Every 28 days from day 0, 28 days' part of it is ordered from [the establishments that do it](#upkeep):

- a fund orders that of the works that it keeps, up to its charge for the kind;
- a household orders that of the buildings that it keeps, by the [tenure](ruleset.md#tenures) on which they are held, up to what it has to spare;
- an actor's buildings are kept by the fund that has a charge for the kind, or else by nobody.

The money stays with whoever gave the order until the work is done. A household sets aside what it has ordered as it does a debt.

## The country

The economy needs this of a rural unit:

- It has an account, which starts with no money, and with what is left of the last harvest of each crop: all of the grain, and of the wine, oil and other produce of the year before what lasts to the next. It has what it uses in 28 days of what its woods and its herds yield, firewood above all.
- On day 0 every unit does its monthly work, for the days until its first monthly work after that.
- It [eats and feeds its animals](population.md#eating-in-a-rural-unit) once in 28 days, for the 28 days to come, from its own stock. What it lacks it goes without, unless it buys it.
- It sows in the season and harvests on the dates of each crop. Whoever has a [share](#rents-dues-and-levies) of the harvest takes it first.
- It works its recipes, such as threshing and making wine, [as much a day](#work-at-home) as it decided at its monthly work. At the end of the day before its monthly work its herds give meat animals, wool and milk, the part of a year's yield for the days since the last. The unit then has them for its next 28 days, as it has what its recipes made. On day 0 they have given nothing yet.
- It works the [sites](#sites) on its land, such as woods and quarries, as far as the city and its own people have a use for what they yield. Firewood comes from there and nowhere else in a town without woods.
- Its own people divide their time in [one order](#work-on-land), and it hires by the day for what they cannot do on its land.
- If its people are all under a bond, it [passes on its surplus](#the-surplus-of-an-establishment) to their masters.
- At its monthly work it [sets what it will send](#stocks-for-sale) and to which market. It sends what its carts can carry.
- It is paid when its goods are sold, buys what its people want on the city's markets with what it has above [its balance](ruleset.md#classes), and pays rents, dues and levies.

## Carriage

The economy needs this of carriage:

- An order to move a quantity of a good from an owner's store, or from a gateway, to a market, to a gateway or to a store of the same owner. Carriage may move less, or nothing, and says how much it took.
- Goods on the way in an account of their owner at the shipment, so that they are counted, and not for sale.
- Arrival before buying. The goods go to the owner's account at the market or in its store on that day.
- What is on its way to each market of each good.
- What a tonne would cost from one place to another, before it is sent.
- Losses on the way entered as spoilage, and the charge paid by the owner on the day of departure to the carrier, or to the outside world for the way beyond the map. What the owner cannot pay to a carrier of the country is a debt, and the goods go on.

## Trade with the outside world

The ruleset says who trades, and in what. An owner may import a good if a [stockholding rule](ruleset.md#stockholding-rules) for that kind of owner and that good, or for a need that it fills, buys at a gateway. It may export one if such a rule has `export`. Nobody else trades with the outside world, and no kind of owner has a part in it that the ruleset does not give. A good that is neither made in the city or its country nor named by any such rule cannot be had once the opening stocks are gone.

The outside markets are the ruleset's and the gateways are the city document's. Which market lies behind which gateway, by which [kinds of leg](ruleset.md#kinds-of-leg), one inward and one outward, and how many metres away, is given when the run starts. The length gives the carriage. If a market lies behind several gateways, goods go by the one where the trade costs least. Nothing can be imported from a market that has no such way, or exported to it, so a run that is given none has no trade with outside markets.

Besides the rule, these limit the trade: what the outside markets sell and buy and how much of it in a year, which goods the [kind of gateway](ruleset.md#kinds-of-gateway) lets pass and how much, and what the owner can pay. The year begins on day 0 and on each anniversary of its date.

- An import is a sale by the outside world. The buyer pays the outside price on that day, or the share of it that the terms give, and the rest is entered as a debt. The goods are in the buyer's shipment from that day, which leaves the outside market and goes by the gateway to a market or to the buyer's store.
- The landed cost of a good is the outside price, the carriage and the duties together.
- Local goods come first. Nobody imports more than what is left of their need after what the market has and what is on its way there, whoever brings it.
- An owner whose own recipes use the good needs as much as it would [ask for on its market](#what-an-establishment-asks-for), and enough besides for the days that the goods take to come, less what is on its way to it. What the market has and is due to have is divided among such owners in proportion to their needs, and each imports the rest of its own for its own store. It sells none of it. It imports whether the landed cost is above the city's price or below, but nothing for work that would not pay. That is when the inputs of a batch, with the good at its landed cost, and the pay of the hands come to more than what the batch makes is worth at the day's prices.
- An owner with no use of its own for the good is a merchant in it. It imports if the city's price is more than the landed cost, and only what its market is short of, to sell there. So a merchant holds as many days' stock as the good's [market rule](#what-a-market-has-and-is-short-of) gives.
- So a smith uses the iron of a nearby mine before any other, even where iron from outside would cost less. Goods from outside undercut those of the city only where [prices move](#prices-that-move), since the price of a good that does not sell then falls to what it is worth.
- An importer spends no more than it has beyond the debts that it owes.
- An export is a sale to the outside world, of as much as the owner [lets go outside](#stocks-for-sale). The goods go from the owner's store to the gateway and are sold there on the same day, so they are never in a shipment.
- Several owners who would bring more to a market than it is short of divide that amount between them in proportion to what each could pay for.

## Every movement

### The categories

These are the [categories](accounts.md#transfers) of transfer that the economy adds. Their numbers are permanent.

- 6, stocking: goods between two accounts of the same owner. No money.
- 7, wages: money or goods from an establishment, a fund, a rural unit or a household to a household.
- 8, surplus: money from an establishment, or a rural unit whose people are all under a bond, to the household or the fund that runs it or is their master, or put into it by them.
- 9, rent: money or goods from the holder of a holding to its superior, or to whomever the due names.
- 10, levy: money or goods from whoever is liable to the payee of any levy that is not a due.
- 11, carriage: money from the owner of goods to the carrier.
- 12, support: money or goods from a fund to an institutional household.
- 13, upkeep: money from a fund or a household to the establishment that does the work.
- 14, remittance: money or goods to or from the outside world for which nothing is given.

Rent, levies, carriage and support may also use the outside world's account, where the payee, the carrier or the keeper is outside the map. Remittance always does. The others are between holders.

A rural unit's account is of a new kind, number 8.

### Goods

- Made: from production to the maker's store. Category 1.
- Used up in making: from the maker's store to production. Category 1.
- Harvested: from production to the holder of the land, and to those who take a share. Category 1.
- Sown: from the store of whoever works the land to production. Category 1.
- Taken to market, sent, and delivered: between the owner's accounts. Category 6.
- Sold on a market: from the owners' accounts there to the buyers' stores. Category 5.
- Imported and exported: between the outside world and the owner. Category 5.
- Eaten, burnt or worn out: from a store to consumption. Category 2.
- Used in upkeep: from the store of the establishment that does it to consumption. Category 2.
- Lost: from any of the owner's accounts to spoilage. Category 3.
- Paid as a wage, a rent, a levy, support or a remittance: from the debtor's store to the creditor's. Categories 7, 9, 10, 12 and 14.

### Money

- For goods on a market: from the buyers to the owners. Category 5, on the day of buying.
- For goods at a gateway: between the owner and the outside world. Category 5, on the day of the trade, and on the day on which the rest falls due.
- Wages: category 7, on the last day of the establishment's week or on the day of the term.
- An establishment's surplus, and what its operator puts in: category 8, on the day of its weekly work. What a household takes back: on the day of the household's own weekly work. The surplus of a rural unit whose people are all under a bond: on the day of its monthly work.
- Rents: category 9, on their dates. Head rents a day later.
- Levies: category 10, on their dates or at the event.
- Carriage: category 11, on the day of departure, and later for what is left of it then.
- Support: category 12, every 28 days from day 0.
- Upkeep: category 13, on the day the work is done.
- Remittances: category 14, on their dates.

Paying arrears takes the category of the debt. Every one of these leaves one account and enters another, so money and each good come to nothing over all the accounts, and [the check](accounts.md#the-check) holds after each system and not only at the end of the day.

## What is simplified

Each of these stands for a rule that the ruleset or another document has, and is exactly where that rule goes:

- Prices are the reference prices. Every rule above reads the price of the day, so nothing else depends on whether [prices move](#prices-that-move).
- Hours have nothing taken off for the trips to work, to the market and to the well, which would come off with the first claim.
- Until buying is built, the market of a household, an establishment or a fund for a group is the nearest in a straight line, and the lowest identifier among equals, whether the run has travel tables or not. [Travel](travel.md#markets) would choose it by the trip, once a week for a household. The demand that a run starts with is worked out before there are tables, so it is by the straight line in any case.
- A fair that is held at the site of another market, on days of its own, is not held in a run, since a kind of work is among the places of one form only. Such a form has no places. The site would have to be a market of both forms.
- Within the city, goods reach a market or a store on the day they are sent, at no cost but the [levies on the way](carriage.md#levies-on-the-way). Without shipments nothing comes from the country or from outside.
- Every harvest is the mean yield of the land. The [harvest factor](mechanisms.md#m15-harvest-variation) multiplies it.
- Animals that get too little fodder are none the worse for it. A herd would yield less in proportion, as it does with too little labour. The animals in the account of a rural unit, such as the young that its herds have given, eat nothing.
- Until buying is built, every input that some market of the city sells counts towards [working capital](#the-surplus-of-an-establishment), whether the market has any or not. Until upkeep and trade with the outside world are built, an establishment that does either keeps money only for its wages.
- Until rents and dues are entered in the [ledger](#debts), what a household sets aside is only what it owes there already.
- The time for which a household [keeps the cost of its needs](#when-a-debt-is-paid) depends on the market of the good that it prefers for each need. On days on which that good is forbidden to it, the market of the good that takes its place, which may have other days, would count too.
- A buyer goes to a daily market once a week, whatever it buys. How long goods [keep](ruleset.md#goods) limits how much is worth buying at once, and so how often to go. Nothing spoils.
- A recipe uses no [capital](ruleset.md#recipes), and is worked whether the establishment has it or not. The capital would limit the batches of a day as the inputs do, without being used up.
- The [cuts](ruleset.md#cuts) that limit how much of an input a venue may use in a year are not applied. They would come off the inputs that a recipe can take.
- The [days off](ruleset.md#terms-of-hire) of a term of hire are not applied, so whoever is hired for one works every day of it. They would take the person's minutes on those days, as a stoppage does.
- A job does not keep when it began. So if a term of hire gives neither days of pay nor a mark on which it ends, its terms follow one another from day 0, and a term of office is taken to last a year.
- A recipe that is left out while the work of a day is settled is not taken up again that day, so a hand may have a little time over. Two recipes that share an input that is not made here are each planned as if they had all of it, so a little more may be made for them than they use that day. It is there for the next.
- What an establishment earns by upkeep, beyond the pay of its people for the work, is the day in ten of whoever runs it, whatever else it could ask for.
- Masters don't hire out their slaves by the day, which Romans did. So nobody under a bond is [called](#who-is-called).
- Jobs stay with those who have them. Hiring, and opening and closing establishments, change who is asked to work and not how work is paid.
- An establishment that has lost its money, and whose operator has none to spare, stays idle. A loan would start it again.
- Loans, pledges, sales of claims, and labour that is owed are not in the ledger. They are further causes.
- A debt is settled only in what it is owed in. The media that its [terms](ruleset.md#obligation-terms) allow would be tried in their order at the same point.
- Rents are paid before levies that are not on events, and both before trade, whatever a household's [recourse list](ruleset.md#recourse) says. The list would put them in order.

## The run state

This is what the economy adds to [the run state](run-state.md), to the digest and to [snapshots](snapshots.md). The number after a column is that of its bytes, and a column that is part of the table's key is marked. What is listed for a part of the economy is added with it.

Work:

- `jobs.minutes` 2, the minutes a day that the person can work, as the household last allotted them, before any stoppage.

Production and work on land:

- `jobs.called` 4, one more than the day on which the person, hired by the day or the piece, was last called to work at their job, or 0;
- `people.called` 4, the same for a person without a job, whoever called them. It comes with the first system that calls such people. Somebody who takes a job or leaves one takes their last day called with them, from the one column to the other, so changing jobs never moves them in the turns;
- `work`, one row for each batch that an establishment has in hand: `work.establishment` 8, key; `work.recipe` 2, key; `work.done` 4, the millionths done of it, from 1 to 999,999. A batch that is finished or not begun has no row;
- `crops`, one row for each crop that somebody has in the ground in a unit: `crops.worker` 8, the household or the unit that works it, `crops.unit` 8 and `crops.crop` 2, key; `crops.area` 8, the area that has been carried through the tasks whose dates have ended. It is removed at the end of the harvest;
- `tasks`, one row for each task of such a crop whose dates have begun and not ended: `tasks.worker` 8, `tasks.unit` 8, `tasks.crop` 2 and `tasks.task` 1, key; `tasks.minutes` 8, the labour done;
- `land-work`, one row for each recipe that somebody works on land or on its own produce: `land-work.worker` 8, the household or the unit that works it, `land-work.unit` 8, the unit that a site is in, or 0 for produce, and `land-work.recipe` 2, key; `land-work.minutes` 4, the labour a day that the worker last decided on;
- `herds`, one row for each herd that somebody keeps in a unit: `herds.worker` 8, `herds.unit` 8 and `herds.herd` 2, key; `herds.minutes` 8, the labour done since the herd last yielded, or since the run started.

The ledger, with wages:

- `debts`: `debts.debtor` 8, `debts.creditor` 8, `debts.cause` 1, `debts.instance` 2, `debts.asset` 2, `debts.due` 4, all key; and `debts.amount` 8. The causes are 1 a wage, 2 a rent, 3 a levy, 4 outside trade and 5 carriage. The outside world is 0.

Markets:

- a kind of identifier for a market;
- `markets`: `markets.id` 8, key; `markets.structure` 4, the building or the open ground at which it is held; `markets.form` 2;
- `market-demand`: `market-demand.market` 8 and `market-demand.good` 2, key; `market-demand.week` 8, what was sought in the current week of the run, and `market-demand.week-1` to `market-demand.week-4`, 8 each, in the four before it;
- `placed-stocks`, the goods of an owner that lie elsewhere: `placed-stocks.owner` 8, `placed-stocks.place` 8 and `placed-stocks.good` 2, key; `placed-stocks.quantity` 8. The place is the identifier of a market or a shipment. It is a table apart from `stocks`, since the key of a table never changes.

Prices, with those that move:

- `prices`: `prices.good` 2, key; `prices.price` 8.

Rents:

- `holdings.received` 8, what the holder has been paid in rent for what is held of the holding since the last date of a due on its receipts.

Funds and upkeep:

- `funds.received` 8 and `funds.last-year` 8, the fund's revenue in its current year and in the one before, or in the first two years what is known of it on day 0;
- `charges`, one row for each charge of a fund: `charges.fund` 8 and `charges.charge` 1, key; `charges.paid` 8, what it has paid in the current year;
- `orders`, one row for each order of upkeep: `orders.establishment` 8, `orders.payer` 8 and `orders.work` 2, key; `orders.units` 8, the units of the kind of work that are to be kept up; `orders.done` 4, the millionths done of it. All the rows are replaced every 28 days.

The country, and others who sell from a store:

- rows of `accounts` and `stocks` for the rural units;
- `sending`, one row for each good that an owner is sending to the city's market, and one for each outside market to which it is sending the good: `sending.owner` 8, `sending.good` 2 and `sending.outside` 2, key, which is 0 for the city's market and otherwise the outside market; `sending.quantity` 8, the quantity a day; `sending.due` 8, what is due to go and has not left. When the owner next decides what to send, what was due is part of its stock again.

Trade with the outside world:

- `outside-trade`, one row for each good with a yearly limit that an outside market has traded in the current year: `outside-trade.market` 2 and `outside-trade.good` 2, key; `outside-trade.sold` 8, what it has sold to the city, and `outside-trade.bought` 8, what it has bought from it.

Shipments are given in [Carriage](carriage.md#the-run-state), and the tables of travel and each holder's markets in [Travel](travel.md).

Each new table raises the number of the format of snapshots, and each new column the version of its section, as [the snapshots](snapshots.md#adding-a-column-or-a-table) require.

These are worked out again and not saved: what a market is short of, the shares of its makers, working capital, what a household sets aside, and the marks of the day.

## Cost

At the ceiling of 60,000 households, 20,000 establishments and 100 goods:

- `debts` has about one row for each hired person and one for each debt in arrears. With 60,000 workers and 56 bytes for a row, that is about 3.4 MB.
- `placed-stocks` has a row for each good that an owner sells. With two for each establishment and four for each rural unit it is 80,000 rows, or about 7 MB with their accounts and index.
- `market-demand` has at most 100 rows for a market.

They are part of the 64 MB that the design allots to establishments, stocks and shipments ([Design](../Design.md), "The allocation").

About 8,600 households a day buy at a daily market. On the day of a market with days of its own, every household whose market it is buys, so such a day costs several times as much. The budget of 5 ms for buying, prices and consumption is therefore an average over the cycle of the market days. Buying has no search and no sorting by price: the work is in proportion to the buyers of the day times the goods they ask for, and to the owners who have goods on the open markets.
