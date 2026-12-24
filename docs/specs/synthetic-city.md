# Synthetic cities

A synthetic city is made by a program at the [ceiling of the design](../Design.md#scale-and-budgets), so that the simulation can be measured against its budgets without a city of that size being drawn. It is regular and dull, and resembles no real place: what it has is the right number of everything. The code is in `crates/tenure-gen/src/synthetic.rs` and `crates/tenure-gen/src/synthetic/`, behind `tenure-gen`'s `synthetic` feature, since the game has no use for it.

It is made from a seed, always the same bytes from the same seed. The seed changes details such as prices and heights. It changes no count but that of the [households in each rural unit](#the-region), so that a measurement of one seed stands for any other. Nothing made is checked in.

## The ruleset

`synthetic::ruleset` gives the files of a [ruleset](ruleset.md) that loads. The seed decides the yield of each crop and the price of each raw material, each within a tenth of the usual, and the prices of everything made from them.

### Goods and trades

There are 100 goods, the most that a ruleset may have:

- `water`, a flow good drawn from wells;
- 11 crops, `crop-01` to `crop-11`. The first four are the staples, which grow on arable land and are the city's food, and the rest grow in gardens;
- 8 materials, `import-01` to `import-08`, which only the outside market sells;
- 80 wares, four from each of 20 trades.

Each trade has an occupation and a kind of workshop of its own, with three workers, and starts from one crop or import. There are 19 of those, so the last two trades both start from `import-08`. Its wares are a chain, a day's work each: `ware-01-1` is made from the material, `ware-01-2` from that, and `ware-01-3` and `ware-01-4` from `ware-01-2`. The last also takes the first ware of the next trade, so that the chains depend on one another. The first two are by weight and the last two are by the piece.

A ware's price is that of the goods and the day's wage that go into it, and a tenth more, so no trade is worked at a loss. The outside market sells the imports without limit and buys the last ware of each trade. It sells no food, which all comes from the land of the rural units. Inside the city there is one form of market, open every day, which sells every good but water.

### Classes and homes

There are six classes and four building types. Every class seeks the share `house` of a building of its own types, and the households are shared out so:

- `notable`: 2%, in great houses;
- `merchant`: 8%, in town houses;
- `craftsman`: 30%, in row houses;
- `journeyman`: 20%, in row houses;
- `labourer`: 10% in row houses and 15% in cottages;
- `poor`: 15%, in cottages.

The priors for a `city`, which is the kind of settlement to start a run with, give the classes exactly these shares, so a run can fill a city whose buildings are in the same proportions.

Notables and merchants are told by their wealth, and craftsmen by their wealth and a trade. Journeymen have a trade, and labourers are labourers, carters and porters. A household that meets none of these tests is `poor`, whatever it holds, so every household has a class.

Every building type may also have a dwelling of the share `loft`. No class seeks one, so a loft stands empty when a run is filled and nobody can move into it.

Every ladder of wants has food, water and a home, and then a number of ten further needs, from one for the poor to all ten for notables. Each is met by one ware from any of four trades, and together they use the last two wares of every trade.

### People

The rates are chosen for a life of about 40 years and, with women marrying at 20 and men at 26, a mean household of about 4.2 people, which is the ceiling's 250,000 people in 60,000 households. Both figures are estimates worked out from the rates, not measurements of a run.

A household that falls into arrears and can't recover leaves for the outside world with all its money and goods, and doesn't come back.

### What is left out

The ruleset has no levies, credit, hazards or diseases, and no institutional households.

## The city

`synthetic::city` gives the files of a [city document](document.md) for a seed and a size. `Size::ceiling` has the counts of the design's ceiling, `Size::maximum` those of the supported maximum, and `Size::tenth` a tenth of the ceiling's, for tests that run on every change. Any other size can be given that leaves room for fields round the town.

A city at the ceiling has:

- 20,000 street nodes and 30,000 segments;
- 10,001 city blocks: 6,000 in the town, 4,000 fields, and one that is not divided into parcels;
- 100,000 parcels, 60,000 in the town and 40,000 in the fields;
- 60,000 buildings with 80,000 dwellings;
- 20,000 workshops;
- 3,000 shared facilities: 2,900 wells and 100 markets;
- 155,000 holdings: 60,000 of a `house`, 45,000 of the parcels that leased houses stand on, 40,000 of field parcels and 10,000 of rural units;
- 10,000 rural units and 8 gateways.

A city at the supported maximum has four times as many of each on a plane of the same size, but for the gateways, of which there are still 8, and the block that is not divided:

- 80,000 street nodes and 120,000 segments;
- 40,001 city blocks: 24,000 in the town, 16,000 fields, and one that is not divided;
- 400,000 parcels, 240,000 in the town and 160,000 in the fields;
- 240,000 buildings with 320,000 dwellings;
- 80,000 workshops;
- 12,000 shared facilities: 11,600 wells and 400 markets;
- 620,000 holdings;
- 40,000 rural units.

Its features are placeholders with plain names, such as `well-0017`. Every feature is authored, so nothing is left for a generator.

### Streets and blocks

The city plane is 10 km on a side, with spot heights a kilometre apart and one district that covers it. Lines of streets run across it from west to east. Between each line and the next, cross streets run from every second node, and those of one row fall between those of the rows beside it, as the joints of brickwork do, so most junctions have three arms. A few more cross streets, in the fields at the south edge and then the north, bring the segments to exactly one and a half for each node.

The town is in the middle, with blocks 44 m by 52 m between the streets. The lines and nodes outside it are spread evenly to the edges of the plane, so the size of the fields depends on that of the city. They are larger than the town's blocks at the ceiling, and shallower at the supported maximum.

Each block that is divided has ten parcels, five facing the line to the south and five the line to the north.

### Buildings

Each town parcel has one building, at the front. The seed draws its height and materials. Its type and the class of its household follow from its place in the order of the buildings, so that any 1,000 buildings in a row have exactly the [shares of the ruleset](#classes-and-homes), and the seed decides only where that order starts. The workshops take the 20 trades in turn.

- Every building has a dwelling of the share `house`, with an open holding. One holding in ten, in every class alike, does not give the class of the household.
- One `house` in four is held freehold. The other three are leased from a lord, who holds the freehold of the parcel; the lords take them in turn.
- Every third building also has a `loft`, which has no holding and stands empty. A run therefore has 60,000 households in 80,000 dwellings.
- Every third building has a workshop, whose operator is left open.

The wells stand in the yards of about one town block in two. The markets are on parcels of the town and are run by the city council.

### The region

Each rural unit has 40 to 80 households, with 3 ha of arable land and 0.4 ha of garden for each. The seed draws the number of households. A lord holds the whole of it, and each lord holds up to 100 units. Its one route to the city takes a lane of its own and then a road that the lord's other units share, to one of the gateways at the corners and the middles of the sides of the plane.
