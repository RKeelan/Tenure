# Synthetic cities

A synthetic city is made by a program, so that the simulation can be measured against the [budgets of the design](../Design.md#scale-and-budgets) without a large city being drawn. It is regular and dull, and resembles no real place. This document specifies its ruleset. The code is in `crates/tenure-gen/src/synthetic.rs` and `crates/tenure-gen/src/synthetic/`, behind `tenure-gen`'s `synthetic` feature, since the game has no use for it.

The ruleset is made from a seed, always the same bytes from the same seed. The seed changes yields and prices, and never how many there are of anything, so that a measurement of one seed stands for any other. Nothing made is checked in.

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
