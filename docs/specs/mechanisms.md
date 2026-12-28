# Mechanisms

A ruleset configures mechanisms and contains no code. The simulation implements a fixed set of mechanisms, and a ruleset supplies their instances and parameters ([Design](../Design.md), "Rulesets"). This document specifies that set. It lists every mechanism that the ruleset sketches name as kept, folded into another or left out, with the reason. For each kept mechanism it gives the type, the parameters, every transfer of money, goods, labour and rights it makes, the reason it is kept, and the sketches that need it.

The set is the smallest typed set that expresses the sketches, by the design's paring rule: a mechanism enters the simulation only if it changes something a run reports, such as who eats, where money goes, who can live where or a finding, or if a builder or player can act on it. Anything else is folded into a parameter of another mechanism or left out. Two institutions that differ in name but move the same things between the same kinds of actor by the same kind of rule are one mechanism with different parameters.

## Conventions

The sketches are cited by short names:

- Rome: [Imperial Rome](../rulesets/imperial-rome.md);
- France: [High Medieval France](../rulesets/high-medieval-france.md);
- England: [Late Medieval England](../rulesets/late-medieval-england.md);
- Babylon: [Old Babylonian Mesopotamia](../rulesets/old-babylonian-mesopotamia.md);
- Song: [Northern Song China](../rulesets/northern-song-china.md);
- Tokugawa: [Tokugawa Japan](../rulesets/tokugawa-japan.md);
- Aztec: [Aztec Tenochtitlan](../rulesets/aztec-tenochtitlan.md);
- the outside ruleset: a ruleset kept outside the repository, whose sketch takes England's list of mechanisms and adds to it.

Kept mechanisms are numbered M1 to M65 and grouped by subject. Each entry has the same parts:

- Type: what a ruleset declares an instance of, and what the instance is attached to.
- Parameters: data from the ruleset, unless the entry says they are facts of the city document or of the scenario.
- Transfers: every movement the mechanism makes. "None of its own" means it decides or bounds transfers that other mechanisms make.
- Kept because: what a run reports of it, or what a builder or player does with it.
- Sketches: those that need it and, where only some do, what each needs it for.

Money is `Money`, an integer count of the base unit of the money of account. Goods are in thousandths of an SI unit, or counts. Shares are in thousandths. Dates are in the modern calendar unless a date expression names another reckoning ([M1](#m1-calendar)). A rate is stated by the day or by the year, and an amount due each term is stated for the term, never for the year.

## Terms

**Account**: anywhere money, goods or labour hours are held: the stock of each owner, and the issue, production, consumption, spoilage and outside-world accounts, through which they enter and leave the simulation. Conservation is asserted over accounts.

**Actor**: a corporate actor ([M35](#m35-corporate-actor)).

**Assessed loss**: one less the harvest factor ([M15](#m15-harvest-variation)).

**Body**: an actor with members ([M35](#m35-corporate-actor)).

**Building type**: the kind of a building, declared as a kind of work ([M55](#m55-work)): its storeys and materials, and what it may house and hold.

**Claim**: a row of the ledger whose creditor's side can be transferred.

**Establishment kind**: a kind of business or workplace, such as a bakery or a smithy, declared with its posts ([M30](#m30-occupation-and-posts)) and housed in a building of a type that lists it ([M55](#m55-work)).

**Fund**: an account of an actor, with its own balance of money and stocks of goods ([M37](#m37-fund)).

**Ground field**: a quantity that varies over the ground ([M57](#m57-ground-field)).

**Harvest factor**: the yearly multiplier on a crop's mean yield ([M15](#m15-harvest-variation)).

**Holding**: one object held by one holder on the terms of a tenure ([M38](#m38-tenure)).

**In hand**: said of a holding whose superior has no one under it.

**Income**: one yearly total of a household's receipts, read at an assessment ([M39](#m39-assessment)) and by the yearly tests of class and status.

**Jurisdiction**: the set of places where an actor's levies, rules and offices apply.

**Keeper**: of a store, whoever has the building it lies in.

**Labour group**: a band of sex and age within which hours are interchangeable ([M32](#m32-labour-budget)).

**Ledger**: the obligation ledger ([M7](#m7-obligation)).

**Mark**: a named day or run of days ([M1](#m1-calendar)).

**Master**: whoever holds a bond on a person ([M26](#m26-bond)).

**Occupier**: the holder at the bottom of a chain of holdings, who works the land or lives in the dwelling.

**Overlord**: the actor to whom an actor answers.

**Owner**: of a stock, the household, establishment, fund or rural unit it belongs to.

**Payee**: of a levy, the fund that receives it.

**Place**: a settlement, a district or ward of one, or a rural unit.

**Post**: a position for one worker of an occupation ([M30](#m30-occupation-and-posts)).

**Reference price**: the ruleset's normal price for a good ([M18](#m18-price-rule)).

**Rural unit**: a village or group of villages outside the city plane, simulated as a small set of rows of totals and updated monthly.

**Standing**: a switch that a place holds by grant ([M52](#m52-standing)).

**Superior**: of a holding, whoever it is held of.

**Switch**: a named choice whose value can change during a run ([M3](#m3-switch)).

**Tract**: a set of parcels, districts or rural units that share a condition, such as the land behind one dyke.

**Wealth**: the money value of everything a household owns, minus everything it owes. Goods count at their reference price, and holdings at their value ([M40](#m40-transfer-of-a-holding)). Debts owed to or by the household count at their full amount, converted to money: goods at their reference price, reckoning units at the day's rate ([M8](#m8-rate-table)), and days of labour at the reference day wage ([M32](#m32-labour-budget)). A debt in several parts, such as a wage paid in money and grain, is converted part by part ([M7](#m7-obligation)). Wealth is measured at an assessment ([M39](#m39-assessment)) and in the yearly tests of class and status.

**Work**: a built thing with a cost to keep ([M55](#m55-work)).

## What the mechanisms require of the simulation

The mechanisms are written against the simulation the design describes, and require these things of it.

* Besides the production, consumption, spoilage and outside-world accounts there is an issue account, where money is created and destroyed. During a run, only the money good ([M5](#m5-money-good)) and the mint ([M6](#m6-mint)) move money through it. The money in existence when a run starts is also [entered against it](run-state.md#money-and-goods-at-the-start). The sum of money over all accounts, the issue account included, is constant. The test suite asserts this daily.
* Labour hours are conserved like goods. For each labour group of each household and rural unit, the hours available equal the hours assigned to each use plus the hours idle, and the tests assert this daily. A rural unit allots a month's hours at its monthly step. It lays out by day the hours for carriage and for dated tasks, so that a day's dispatches and tasks draw on that day's hours and cannot exceed them.
* One ledger records every obligation ([M7](#m7-obligation)). Obligations are not stocks and lie outside the conservation identities, but every settlement of one is a conserved transfer, and a test asserts that the two sides of every row agree.
* Every stock has an owner and a store, the same by default.
* An actor's money and stocks are kept by fund, with at least one fund to an actor.
* A rural unit is stepped monthly and is a small, bounded set of rows. The rows give land by kind and holder; stock by owner; people by age band, sex, status and labour group, with the month's hours of each group; households by tenure and class, with their loans, pledges and steps of recourse as totals and counts drawn from the row's mean and a spread; and one value for each ground field. Harvests are filed under their dates.
* What a run changes is run state, which is laid over the city document. It consists of the holder of each holding, its charges and its division into parts; areas of land by kind; assessments; the value of each switch and standing; and the progress and condition of every work. A run changes the geometry of parcels and streets only by command and by private building ([M65](#m65-private-building)). A feature may be planned, with a builder whose fund builds it.
* Besides trade at prices, the outside world's account makes and receives declared transfers of money and goods for which nothing is paid. Persons cross it by rule. An actor may be seated there. The outside world may be the debtor or creditor of an obligation, may own goods that pass through the map, and may give or receive labour that is owed. Reports state a settlement's fiscal balance with the outside world, and the persons who crossed it, as well as its dependence on outside trade.
* The weekly and monthly passes are fixed spans of 7 and 28 days counted from the start of the run, independent of the ruleset's calendar.
* A levy on an event ([M42](#m42-levy)) is settled within the day's carriage and buying passes. When the travel tables are built, the levy points along a route are listed for each pair of travel zones and each gateway route, so that no pass has to search a route for them. What a shipment pays each payee is worked out at passage, from its goods, their value and its payer, under the rules then in force. A change that adds, removes or moves a levy point rebuilds the lists. A payee is read at passage, so a change of payee does not.
* Wages, rents, the value of a holding and the price of a person are fixed by the ruleset in the first version, and no price responds to the quantity of money. Whatever creates money, or lets an actor take it without return, is therefore bounded by data.
* The mechanisms say what each transfer is, who its parties are and which period's values a rule reads. The order of a day's passes belongs to the specification of the economy. Three rules hold for every mechanism. A rule reads the values of the last completed period unless its entry says otherwise. Goods in transit are their owner's until delivered. A ruleset in which the prices or the dues of one period depend on one another in a cycle is refused when it is validated.

## Kept mechanisms

### Time and changing rules

#### M1 Calendar

The mapping from the simulation's count of days to the dates in which a ruleset states its rules. Each day has a place in a base solar year, in any number of repeating cycles of days, and optionally in one lunisolar reckoning. Other mechanisms hold date expressions, which the calendar resolves for the year ahead and files under their days, so that no daily system evaluates a date rule. A mark is a named date expression that several mechanisms share—a feast, a rest day, a fast day, a term day, a season—and has no effect of its own.

- Type: one calendar per ruleset, with marks declared on it.
- Parameters:
    - the base year: the modern calendar, or a declared year, with named months of stated lengths, a leap rule and the day on which it begins. A declared year may be the solar year of its world. Then the solstices and equinoxes fall on stated days of it, and daylight follows the fraction of the declared year elapsed, in place of the Earth's year. Otherwise the day on which it begins is a date in the modern calendar;
    - cycles, each with a length in days and an epoch: a week of any length, a market cycle, a sixty-day cycle;
    - at most one lunisolar reckoning: a table of month starts and intercalary months for the years it covers, and a rule beyond the table, with months by mean lunation in integer arithmetic and intercalation by the solar terms or by the spring equinox;
    - the Julian calendar, built in as a second way of writing a solar date;
    - anchors, from a fixed set the simulation implements: Easter by the Julian computus; the solstices, equinoxes and 24 solar terms; the first day of the lunisolar year; the start and end of a crop's harvest ([M13](#m13-recipe));
    - marks: a name, a date expression, tags for reports, the kinds of settlement it applies to, and whether it is a slot each settlement fills, such as its market day.
- A date expression is one of: a month and day in any reckoning; days before or after an anchor, optionally moved to a named day of a cycle; every occurrence of a day of a cycle; numbered days of every lunisolar month; a range between two expressions; any of these every so many years; a day counted from the start of the obligation that holds it; a slot.
- Transfers: none.
- Kept because: every due date, market day and season resolves through it, a lunisolar year of thirteen months has thirteen monthly rents, and a builder fills a town's slots.
- Sketches: all eight.

#### M2 Working time

The hours a person can work on a day. They are bounded by daylight at the settlement's latitude less a seasonal allowance, and by stoppages on marked days, when a share of the labour of stated establishments or occupations is withdrawn or the day is cut short. The days anyone works in a year are a result of hiring, never a parameter.

- Type: one daylight rule per ruleset, with the latitude a fact of the city. A stoppage is a rule on a mark.
- Parameters: the latitude, or a monthly table of daylight; working hours as daylight less a number of hours, by season; the establishment kinds that may work or trade after dark, less any a body forbids its members ([M35](#m35-corporate-actor)). For each stoppage: the mark; whom it binds, by establishment kind, occupation, and town or country; the share of labour withdrawn; hours cut from the end of the day; whether markets close; whether owed labour ([M33](#m33-labour-obligation)) may be called.
- Transfers: none of its own. On a stoppage the withdrawn hours are not delivered and their day wages are not paid. Hire by the term is paid as usual.
- Kept because: it changes what a day labourer earns in a year and what an establishment makes in winter.
- Sketches: all eight.

#### M3 Switch

A named choice with two or more values, declared by the ruleset and set from outside it: by the scenario, by a command, or by a trigger. A trigger is a rule by which an actor sets the switch while a condition holds. Any instance of any mechanism may be conditioned on a switch, and any parameter may be given a value for each of a switch's values. The exceptions are the declarations that fix the accounts: the money of account and its units, the money good and its par, the units of goods and the labour groups. A ruleset that puts one of these under a switch is refused when it is validated. Changing a switch is not changing the ruleset: the values are declared in the ruleset, the value in force is run state, and each change is journalled as a command. The sketches' dearth response is a trigger with the measures placed under its switch. A trigger serves equally well an actor that acts when a price is too low, a work fails or an epidemic approaches.

- Type: a switch declared by the ruleset. A trigger is a rule on a kind of actor, attached to a jurisdiction, a condition and a switch. On a switch held for each place, a trigger is applied to each place of the jurisdiction, reads a condition measured there and sets the value for that place.
- Parameters:
    - the name, values and default; whether one value is held for the run or one for each place or jurisdiction;
    - who may change it: the scenario, at the start (a regional variant) or by a schedule of dates; a command, and whether a player's in Scenario mode; a trigger;
    - a trigger's condition, one of: a good's price above or below a multiple of its reference price, or a sum, for so many days; the days of supply in the actor's stores; the assessed harvest ([M15](#m15-harvest-variation)) of the jurisdiction's units; a count of households, a revenue, or arrears, in a place; the condition of a work ([M55](#m55-work)); the share of buildings or land a hazard destroyed ([M58](#m58-hazard)); an outbreak here or behind a gateway ([M61](#m61-disease)); the count of households at a step of recourse ([M50](#m50-recourse));
    - what ends a trigger: the next harvest, the condition back within a margin, or a term;
    - a trigger's delay, and the value it sets; whether in Scenario mode it acts or raises a finding for the player.
- Transfers: none of its own. A change takes effect at a day boundary. An instance switched off creates no new obligations, and those already created stand. The measures a trigger commonly switches are closing a gateway to a good or forbidding units to send it out ([M23](#m23-gateway-and-outside-market)); a forced release, a sale from public stock, or buying to support a price ([M19](#m19-stockholding-rule)); a ceiling or floor ([M18](#m18-price-rule)); a distribution ([M46](#m46-distribution)); a cut in the quantity of an input that recipes may use ([M13](#m13-recipe)); remission of a levy ([M42](#m42-levy)); hire on works ([M55](#m55-work)); loans of seed and food ([M48](#m48-loan)); enlistment ([M34](#m34-institutional-household)); measures against an outbreak ([M61](#m61-disease)).
- Kept because: a builder or player acts on it, and a run shows the same households under two regimes. What an actor does in a dearth changes who eats, and a player can take each measure in the trigger's place.
- Sketches: all eight. Babylon has no trigger for a dearth, which it meets by debt.

### Money and obligations

#### M4 Money of account

The units in which every sum is stated and the base unit in which every sum is held. The simulation does not model coins.

- Type: one per ruleset.
- Parameters: named units, each an integer number of base units; the unit accounts and reports are kept in; the base unit, which is finer than any coin and divides every named unit and every fraction that the ruleset's prices and wages use. A named unit need not be a coin. Ratios are fixed. The precision of the fixed-point price and the one rounding rule for a price times a quantity are fixed by the simulation, not parameters of the ruleset. Where a period used one word for different counts, each count is its own unit, and a second money at a fixed rate is further named units. Sums in the sketches reach 10^13 base units, so `Money` is a 64-bit integer.
- Transfers: none. Every movement of money is a whole number of base units, and none creates or destroys money except through the outside world and the issue account.
- Kept because: every report of money depends on it.
- Sketches: all eight.

#### M5 Money good

The ruleset names one tracked good as the stuff its money is made of, with a par: so many base units to a thousandth of the good's unit. A stock of the good and a balance of money convert into each other at par, at no cost, whenever an owner has one and needs the other. The good has no market price, and is otherwise eaten, worked, carried, levied and traded as any good is.

- Type: a rule on the money of account, naming a good. At most one per ruleset.
- Parameters: the good; the par; the price at which the outside world sells and buys the good at each gateway, below par by about the cost of carrying it in.
- Transfers:
    - monetising: the owner's stock of the good to the issue account, and the same value of money from the issue account to the owner, when a payment is due and the owner is short of money;
    - demonetising: the reverse, when the owner's consumption or a recipe calls for the good and its stock is short.
- At the start of a run the issue account holds the good at par against the money then in existence. The money it has issued by conversion and its stock of the good offset each other at par, which is asserted daily. Demonetising is limited to the stock the account holds. Money issued by a mint ([M6](#m6-mint)) is a separate total of the same account and is no part of this identity.
- Kept because: the money in the city rises with deliveries of the good and falls as it is consumed, which a run reports beside outside trade, and a tribute paid in it can be spent.
- Sketches: Babylon (weighed silver, which enters only by trade and which smiths work); Aztec (cacao, which arrives as tribute and in merchants' loads and is drunk).

#### M6 Mint

A recipe whose product is money: metals, fuel and labour go in, and money at a face value comes out from the issue account. Only Song needs it. The general case is any state that strikes coin from metal bought or mined on the map.

- Type: a recipe ([M13](#m13-recipe)) with money as its output, allowed only in establishments of a named kind of actor.
- Parameters: the inputs for a batch; its face value; the yearly quota, which is data.
- Transfers: inputs from the mint's stock to the production account; workers' hours and wages ([M31](#m31-term-of-hire)); money from the issue account to the keeper's fund, at face value, as each batch is finished. Each batch is added to the account's total of minted money, which the quota bounds.
- Kept because: it is a source of a state's income, an employer and the largest buyer of copper.
- Sketches: Song (17 mints casting about five million strings a year).

#### M7 Obligation

Anything owed—a wage, a rent, a levy, a loan, a price left owing, damages—is a row of the ledger, with a debtor, a creditor, an amount, a due date and a denomination. The denomination is the money of account, a named good, a reckoning unit ([M8](#m8-rate-table)) or a day of a labour group. An obligation stays in its denomination until settled, and each kind says in what it may be settled and who chooses. What is unsettled when due is carried as arrears in the original denomination.

- Type: a property of every instance that creates obligations. The ledger is run state.
- Parameters: the denomination; components and their proportions, as a salary of money, grain and cloth has; the media of settlement in order, and whether payer or payee chooses; the rate for each substitution, from a rate table or the market price times a factor, and for days of labour a day rate, which is an amount a day or a share of the labour group's reference day wage ([M32](#m32-labour-budget)); for goods, the place of delivery, who bears the carriage, and the distance beyond which the payer's duty to carry ends.
- A row also records the debtor, which is a person, a household, an establishment, a fund, a body, or a holding, meaning whoever holds it on the due date; whether the creditor's side can be transferred, and for a claim on an actor the place at which and the good in which it is payable; and any charge rule ([M48](#m48-loan)) and security ([M49](#m49-security-and-default)). Either party may be the outside world, for a price left owing on trade through a gateway ([M23](#m23-gateway-and-outside-market)).
- A claim may be sold. The ruleset names who buys: dealers of a stated occupation or the lenders of [M48](#m48-loan). It also names the discount from the claim's face. The discount is a rate for the time to its due date plus a rate that rises with the issuer's outstanding claims, measured as a multiple of its yearly revenue. A claim may have no due date and be payable on presentation at its named place, as a note is. Its discount is then the second rate alone. Its issuer redeems what is presented as far as the named fund holds the money or the good, and the rest stands.
- Transfers:
    - in the stated good: from the payer's stock to the payee's at the place of delivery. Carriage is reserved as for any shipment. What is dispatched is recorded against the row, so that nothing is sent twice, and it stays the payer's until it reaches the place of delivery. The row is settled by the quantity that arrives there: a loss on the way leaves the balance owing, and a loss beyond that place is the payee's;
    - in money for a good: the quantity times the rate, rounded by the money rule;
    - in a substitute good: the quantity owed times the equivalence;
    - in labour: hours, through [M33](#m33-labour-obligation). A day owed is a working day of the season in which it is served, whatever its length ([M2](#m2-working-time)), and part of a day served is credited as that fraction of the day's working hours;
    - the sale of a claim: the creditor's side from the holder to the buyer, and its face less the discount, in money, from the buyer to the holder;
    - a shortfall moves nothing and stands as arrears;
    - a row struck out without settlement, by remission, service for a term, death or flight, moves nothing and is added to a written-off total by cause.
- Kept because: a wage in grain feeds a household without a purchase, a levy in kind delivered to a distant depot is carriage the payer bears, debts stated in goods are how credit works in two sketches, the discount on a claim is what a supplier paid in paper loses when its issuer over-issues, and a run reports arrears and sums written off.
- Sketches: all eight.

#### M8 Rate table

A list of official rates at which goods and reckoning units convert to money in settling obligations. It does not set market prices. A reckoning unit is a named unit that nobody holds, such as a second money at a moving rate, declared so that obligations can be stated in it.

- Type: an instance declared by the ruleset, posted by a named actor or by the ruleset itself.
- Parameters: the poster; the reckoning units; entries, each a good or reckoning unit with a rate that is fixed, a table by date from the scenario, or the market price times a factor; the bounds within which the poster may revise a rate, which it does as a step of its recourse ([M50](#m50-recourse)).
- Transfers: none.
- Kept because: the gap between official rate and market price is a gain to payer or payee that a run totals, and a moving second money changes the worth of incomes stated in it.
- Sketches: Babylon (the ruler's list of equivalences); Song (tax converted at the receiver's rate; iron coin against bronze); Tokugawa (the lord's price for the silver part of the tax); Aztec (the plain cape at a par).

### Goods and production

#### M9 Good

A kind of thing held in stocks. A good is tracked only if a household, an establishment or a levy treats it differently from the goods around it, and a grade that is treated differently is a separate good.

- Type: a good declared by the ruleset.
- Parameters:
    - the unit: an SI unit held in thousandths, or a count (piece, head, pair, tonne of burden);
    - the chargeable mass of one unit: its mass, or more for a bulky good such as firewood, charcoal or hay, which fills a cart or a hold before it reaches the load's weight. Carriage is charged on it;
    - keeping: the share lost each day in a household's store, which a store's own rate replaces ([M20](#m20-store));
    - wear: the share lost each day in use, for durables;
    - livestock: counted by head, able to walk to market, with the fodder a head needs each day;
    - capital: whether it can serve as an unconsumed input of a recipe or of carriage, as draught animals, ploughs and boats do;
    - its price rule ([M18](#m18-price-rule));
    - display measures: the period's measures and their SI equivalents, for reading sources and printing reports.
- Transfers: spoilage, from each owner's stock to the spoilage account, daily at the keeping rate; wear, from a stock in use to the consumption account.
- Kept because: it is what stocks, prices and consumption are reported in.
- Sketches: all eight, each inside the design's ceiling of 100 goods with flow goods counted.

#### M10 Flow good

A good that exists only as a daily capacity, at a facility or in a practitioner's working day, and is never stocked: water at a well, a bath, a healer's attendance. Each day the capacity is allotted among those who seek it. What is taken is used that day, and what is not is lost.

- Type: a good of the flow kind. Its capacity is a parameter of a facility or building type, or the output of a water network ([M56](#m56-water-network)).
- Parameters: the unit (litres or m³ a day, or attendances); capacity by facility and season, or for a service the days of the practitioners assigned; the fee, which is nothing, a fixed sum or a schedule by the buyer's class and by the occasion of the need; whether carriers may take it and sell it on, counted once on delivery; whether a facility may hold it as a stock, which only a cistern does.
- Transfers:
    - each day, from the production account to the facility up to its capacity; from the facility to each user, with competing claims resolved as the design resolves them; and from the user to the consumption account the same day. Capacity not taken goes to the spoilage account;
    - the fee, from the user to whoever runs the facility;
    - a cistern: rain from the production account, by roof area and rainfall, or carried water, into its stock, and from the stock to the household when drawn, up to the lesser of what it holds and the outlet's capacity for the day.
- Kept because: it decides who goes short of water, and it lets a service be bought without a stock being invented for it.
- Sketches: all eight, for water.

#### M11 Need

A named need that any of several goods can fill, each at an equivalence: bread grain, fat, drink, fuel, light. Ladders of wants ([M28](#m28-ladder-of-wants)) and rations refer to needs. Within a need a household takes the most preferred member that its status and the day's marks allow and whose cost for the whole need fits what its ladder allots to that need from the money it has to spend in the period ([M28](#m28-ladder-of-wants)). Otherwise it takes the next.

- Type: a need declared by the ruleset, with goods as its members.
- Parameters: the members, each with the quantity that fills one unit of the need; the order of preference by class; the marks on which a member is forbidden, and to whom.
- Transfers: none of its own. It decides which good the purchase and consumption transfers carry.
- Kept because: it decides who eats what in a dear year, and what a fast day does to the demand for fish.
- Sketches: all eight.

#### M12 Restriction

A rule that reserves an act concerning a good to a status, a class or the members of a body, within a jurisdiction. The act is buying, holding, using or making the good, selling it at retail, buying it to sell again, carrying it on a stretch of route, or taking it through a gateway. Others are shut out, confined to a named market, limited to selling wholesale to the privileged, or admitted for a fee.

- Type: a rule on a good or group of goods, attached to the act, to a place (a jurisdiction, market, leg or gateway) and to those it favours.
- Parameters: the act; the privileged; what others may do; the fee, as a share of the goods' value at the city's price or a sum for a load, and its recipient; first and last dates, or a switch; the share that complies; for the rest, the factor on the price, above or below one, at which forbidden demand is met from ordinary supply; whether goods received as awards and gifts are exempt; any duty that goes with the privilege ([M33](#m33-labour-obligation)).
- Transfers: the fee, from the outsider to its recipient, on each shipment or sale. Otherwise none of its own: the rule decides who may be buyer, seller or carrier in the transfers of [M17](#m17-market), [M21](#m21-carriage-mode) and [M23](#m23-gateway-and-outside-market). The leak is an ordinary sale at the price times the factor.
- Kept because: it changes what a household of a status can buy and which households earn the income of trade and carriage, and an actor or player grants or decrees it.
- Sketches: all but Babylon.

#### M13 Recipe

A rule that turns inputs into outputs in one step of work. The inputs are goods consumed, capital used without being consumed, and hours of labour. The outputs are one or more goods. Every good that is not imported comes from a recipe. A crop is the field form of a recipe: so much seed and labour for a hectare of a land kind, and so much product in a mean year, arriving at a harvest date. The year's harvest is the mean times the harvest factor ([M15](#m15-harvest-variation)) and times factors for the water, inputs and labour the crop received and for the land's condition ([M14](#m14-land-use)). A herd is the same thing on grazed land, with livestock as its capital.

- Type: a recipe declared by the ruleset, attached to a venue: an establishment of a kind ([M30](#m30-occupation-and-posts)); a household, for work done at home; a rural unit, for rural crafts; a site of extraction (a mine, quarry, salt pan, fishery or forest), where output needs only labour up to the site's capacity; or, for a crop, a land kind, where it runs on a rural unit's or a field parcel's land for the occupier.
- Parameters:
    - inputs consumed for a batch; capital used, with its wear, and the rate at which an operator who lacks it hires it from a household with some to spare, such as an ox, a plough team or a pack animal;
    - labour: hours for a batch by occupation ([M30](#m30-occupation-and-posts)), or for a household venue by the labour groups any of which can do the work ([M32](#m32-labour-budget)). Limits by status are stated once, on the occupation;
    - outputs, including by-products and, for a facility, the capacity of a flow good;
    - a per-head form for a household: output for each member each day with no input, which is how night soil arises;
    - a custom form, in which a facility works the recipe on a customer's goods and returns the output less a fee ([M42](#m42-levy));
    - the season in which it runs; a site's capacity in a day;
    - cuts: under a switch, the most of an input that one venue may use in a year in a set of recipes together, such as every kind of brewing from rice. Where several cuts limit the same input at a venue, it keeps within each;
    - for a crop:
        - seed for a hectare; mean yield for a hectare, gross of seed, with a multiplier for the grade of land each unit or parcel carries in the city document;
        - outputs in the form they are stored in, with by-products (straw, fibre, fuel);
        - labour days for a hectare for each task, by the labour groups any of which can do the work ([M32](#m32-labour-budget)), each task with its dates, and the capital used, such as a plough team to so many hectares;
        - on irrigated land, water for a hectare by season, and the yield lost for each part not received ([M56](#m56-water-network));
        - inputs with a response (bought fertiliser, night soil, green manure): the quantity for a hectare and the yield factor at each level;
        - the dates of sowing and harvest; for a tree crop, the years to bearing; whether it can be a second crop; its variation group ([M15](#m15-harvest-variation));
        - for a herd: head to a hectare, the yearly output of a head (wool, young, milk), and fodder for a head each day when there is no grazing.
- An establishment keeps its own balance and stock, as the design gives: it buys its inputs and pays its wages from them, and passes what remains to whoever runs it. At each weekly pass it keeps back working capital and passes the rest. Working capital is the cost, at the day's prices and wages, of the inputs and wages for a stated number of weeks of output. A week's output is what would meet its share of a week's usual demand, so a bad week does not leave it too little to start again. The number of weeks is a parameter of the kind of establishment. One short of an input works the batches it can. One that cannot cover its wages sheds hired labour, and closes when no post can be filled.
- Transfers:
    - inputs from the venue's stock (an establishment's own, or a household's), or the customer's, to the production account; hours from the workers' households to the establishment, or for a household venue from the household's own day; wear of capital to the consumption account, and the hire of capital from the venue's balance to its owner; outputs from the production account to the venue's stock, or the customer's;
    - for a crop, at sowing, seed and inputs from the occupier's stock to the production account. An occupier short of seed sows less;
    - through the season, labour hours from the households that work the land (its own, hired or owed), and wear of capital and a herd's fodder from the occupier's stock to the consumption account. Where labour within a task's dates is short, the area carried through the task is cut in proportion;
    - at harvest, outputs from the production account to the occupier's stock, at the field. Shares taken at the field ([M42](#m42-levy)) move next, before anything is carried.
- Kept because: it sets who makes what and how much labour each good costs, the experiment that removes an input tests it, and where grain is ground at home the hours come out of the labour a household can sell. A crop is where food comes from, the experiment that halves a harvest acts on it, and a household that eats its seed has no crop the next year.
- Sketches: all eight.

#### M14 Land use

A rural unit, and each field parcel inside the plane, holds its land as areas of the kinds the ruleset declares. A plan assigns each kind's area, each year, to courses: a crop, a crop followed by a second crop, fallow or grazing. Land moves between kinds by conversion. A kind may carry a condition, a number that falls with cropping, recovers with rest and multiplies the yield.

- Type: land kinds, courses, grades and conversions declared by the ruleset. Areas by kind and holder are facts of the city document, and run state once a run changes them.
- Parameters:
    - kinds: whether cropped, grazed, a site of extraction ([M13](#m13-recipe)) such as a wood cut for fuel and timber, or closed to all use; a condition the kind depends on (a work in condition, a share of a water source), without which it reverts to a named kind;
    - courses: the crop ([M13](#m13-recipe)) or fallow; its share of the area; whether the courses rotate; the share that carries a second crop;
    - grades: the grades of land that each unit or parcel carries in the city document, by which a crop's yield is multiplied ([M13](#m13-recipe)) and an assessment rated ([M39](#m39-assessment));
    - conversions: from and to; labour days and materials for a hectare; years before the new kind bears; what it requires (a work, a switch, a holder with a stated share of the unit's arable) what it ends (a common right, [M16](#m16-common-right)), and the share of a water source it takes from the outlets below it ([M56](#m56-water-network));
    - the plan rule: fixed, or responsive. In a responsive plan a holder each year moves up to a stated share of area toward the higher net return at last year's prices, measured by the hectare where land is short and by the day of labour where labour is short;
    - the land's condition (only Babylon needs it, for salt in irrigated soil; the general case is land exhausted by continuous cropping): a number held for each land kind of a unit, with the fall for each crop taken without fallow, the recovery for each fallow year and each flood, a floor, and for each crop the condition below which it cannot be grown.
- Transfers: a conversion moves labour hours and materials from the holder's stock to the production account. Area moves between kinds, and the unit's total is conserved. The condition moves nothing: it scales a crop's harvest.
- Kept because: it sets what a unit can grow, a builder states each unit's land, and an actor or player reclaims and encloses. The condition makes the fallow share a choice whose cost arrives years later, reported as falling yields.
- Sketches: all eight. The condition: Babylon (a fall of a tenth, a floor of a third, wheat failing before barley).

#### M15 Harvest variation

The rule that draws the harvest factor: for each year, weather region, rural unit and group of crops, a multiplier on mean yield, drawn in integer arithmetic from the seed, the unit, the year and the purpose. Levies and loans that remit by loss read the assessed loss.

- Type: one rule per ruleset, with crop groups and weather regions as instances. Every rural unit, field district and outside market belongs to a weather region.
- Parameters: for each crop group, the coefficient of variation, a floor and the correlation of one year with the next; correlation between units, by bands of distance or a shared water source, and between regions and crop groups; weather events (frost, drought, insects), each with a frequency, a season, the land struck and the share lost, which may be nothing where the event only marks the harvest for a disease to read, as a wet harvest does ([M61](#m61-disease)); for each water source of [M56](#m56-water-network), a yearly factor on its capacity, drawn in the same way and correlated with the harvest of the region that feeds it; the date before harvest on which the year's factor becomes known; years a scenario fixes. A flood or the failure of a work is a hazard ([M58](#m58-hazard)), drawn once there.
- Transfers: none. It scales a crop's harvest ([M13](#m13-recipe)), [M23](#m23-gateway-and-outside-market)'s outside prices, [M45](#m45-remittance)'s deliveries and a water source's capacity ([M56](#m56-water-network)).
- Kept because: a run of bad years is what a food supply has to survive, and the independence of distant regions is what makes imports an insurance.
- Sketches: all eight.

#### M16 Common right

A right of a set of households to take something from land they do not hold: grazing, fuel, timber, grass for manure, fish and fowl. It holds in a season, up to a limit, sometimes for a due, and it ends when the land is enclosed, reserved or reclaimed.

- Type: a rule attached to a land kind in a rural unit or district and to its holders: the members of a body, the households of the unit, or everyone.
- Parameters: the season; what may be taken, as head grazed for each holding by its size (the stint) or a quantity of a good for a household in a year; the due for a head or a load, and its payee; what ends it, which is a conversion of the land ([M14](#m14-land-use)), a superior's reserve, or reclamation by anyone where the right is open to all; whether those who lose it are paid.
- Transfers: goods from the production account, at the land's capacity as a site of extraction ([M13](#m13-recipe)), to the household's stock, for the household's own hours; the due, from the household to its payee. Grazing by right adds to the head a holder's herd may carry and moves nothing.
- Kept because: it supplies the fuel, animals and manure of households with little land, and enclosure is an act whose cost to them a run reports.
- Sketches: all but Rome, which lets its public pasture.

### Markets, stocks and carriage

These mechanisms are written for every good, with food as the main case.

#### M17 Market

A place where goods are offered and households buy. Carriage brings goods to it from producers, stockholders and gateways. The goods stay their owner's until sold, and a household assigned to the market buys from that stock at the day's price.

- Type: a shared facility in the city document, of a form the ruleset declares.
- Parameters: the form, a market place held on stated days or standing retail frontage open every day; its days, as a date expression with the offset from neighbouring markets as a slot; hours, bound to daylight or not; the groups of goods sold there, a household being assigned one market for each of a small fixed number of groups; the sale-only rule, by which a good may be sold only at a market in a jurisdiction; who is assigned, which is households by travel time and the rural units of a district obliged to bring their surplus.
- Transfers:
    - stocking: goods from the owner's store or shipment to the market, still the owner's, who pays the carriage;
    - purchase: goods from the seller's stock on the market to the buyer's stock, and money from buyer to seller, the price times the quantity, rounded by the money rule. Where several owners have the good on the market, a day's sales are divided among them in proportion to their stock there, so that each owner's receipts and unsold stock follow from one rule. Where terms of credit apply ([M48](#m48-loan)), the share paid down moves on the day and the rest becomes a row of the ledger. Carriage is paid once, by whoever bears it. Where the ruleset allows it, the buyer settles in another good at a rate ([M7](#m7-obligation), [M8](#m8-rate-table)). This expresses barter and payment in the staple;
    - a short market's stock is divided among its buyers in proportion to what they sought, and unsold stock stays.
- Kept because: a household can eat only what reaches its market, and a builder places markets and sets their days.
- Sketches: all eight.

#### M18 Price rule

How the price of a good is set. Each good has one of four rules, and an actor may bound a market price.

- Type: a rule on a good.
- Parameters:
    - the reference price, which is the starting price and the base for thresholds;
    - market, the default: the design's damped daily step, set by the city's supply against a target. The ruleset gives the damping, the largest step in a day, and the target, which for a harvested good, or one made in a household or a rural unit from such a good alone, is the days to the next harvest plus a carry-over, and otherwise a number of days of usual demand. Supply is what owners would sell. It counts goods in transit to the city, and not what a buyer keeps for its own use. Nothing bounds the price at the landed cost of imports, which affect it only by arriving;
    - derived: the cost of the inputs of a named recipe at the day's prices, plus any fee taken in kind ([M42](#m42-levy)), plus a fixed allowance for each unit of input. This expresses an assize of bread and ale. Derived prices are worked out in order of dependence. A ruleset in which one depends on itself, directly or through others, is refused when it is validated;
    - par, for the money good ([M5](#m5-money-good));
    - posted, for a monopolised good ([M44](#m44-monopoly-of-a-good));
    - bounds, under a switch: a ceiling or floor, as a multiple of the reference price or a sum, set by a named actor in its jurisdiction, and a compensation for each unit sold under a ceiling.
- Transfers: under the derived rule the allowance is part of what the buyer pays the maker. Compensation is money from the actor's fund to the seller for each unit sold. A ceiling below the market price slows the release of stock and the deliveries of rural units, so the market is rationed, which needs no rule of its own.
- Kept because: the price is what every household's budget meets, and a ceiling or floor is an actor's or player's decision.
- Sketches: all eight, Babylon and Aztec by the market rule alone.

#### M19 Stockholding rule

The rule by which an owner acquires a stock of a good, keeps part for its own use and lets the rest go. The design's rule, release at the rate that lasts to the next harvest and faster as the price rises, is the default, also for most owners with no rule ([Stockholding rules](ruleset.md#stockholding-rules)). The parameters cover a merchant who buys to resell, a public granary with a buying and a selling price, an institution filled by levy and emptied by rations, and a household whose income arrives in a good.

- Type: a rule on a kind of owner (a class of household, a kind of establishment or fund, a rural unit) for a good or a need.
- Parameters:
    - own use, kept back first: consumption and the inputs of recipes until the next receipt, seed, and a reserve of so many days or so large a share of receipts;
    - acquisition: receipts only; purchase after harvest, up to the owner's storage and balance, when the expected rise exceeds the cost of storing; purchase at a gateway of what the city has too little of, to sell again only when the city's price exceeds the landed cost; or, for a public stock, purchase at a stated price or a premium on the market, up to a yearly limit and a fund;
    - release: the design's pacing and response to price; for a public stock, a threshold and a selling price; a multiplier under a switch, which is a forced release; yearly turnover of a reserve;
    - the channel: sale on a market, a distribution ([M46](#m46-distribution)), a loan in the good ([M48](#m48-loan)), or a consignment ([M24](#m24-consignment));
    - the order of goods in which an owner short of money sells stock, as a step of its recourse ([M50](#m50-recourse));
    - export of what the owner lets go beyond what the city's markets are short of, or of all of it where prices move and an outside market returns more than the city's price.
- Transfers: purchase, as money from the owner to the seller and goods to the owner's store; release by sale, as stocking a market and then [M17](#m17-market)'s purchase. The other channels make their own.
- Kept because: stocks carry a city from one harvest to the next, a run reports them in days of supply, and a public granary's fund and prices are decisions.
- Sketches: all eight.

#### M20 Store

A kind of storage, with the rate at which each group of goods is lost in it, a capacity, and optionally the right to hold goods that belong to someone else. Goods held for another stay their owner's, and ownership can pass by sale without the goods moving.

- Type: a kind of store declared by the ruleset, attached to a building type, a class's dwelling, a rural unit, or a depot on a route.
- Parameters: for each group of goods, the share lost in a year; capacity; whether it holds others' goods, and then the rent, in money or as a share of the goods; whether the keeper makes good losses; whether it is fireproof ([M58](#m58-hazard)).
- Transfers: spoilage from the owner's stock to the spoilage account at the store's rate, and where the keeper is liable its value from keeper to owner; rent from owner to keeper; a sale in store, in which the stock changes owner where it lies, money moves from buyer to seller, and no carriage is reserved until the goods are taken out.
- Kept because: the loss rate decides how much of a harvest is left by summer, a builder places warehouses, and sale in store is how goods at a distant market are held.
- Sketches: all eight.

#### M21 Carriage mode

A way of moving goods: a load, a speed, a cost for each tonne-kilometre that is the same for every good, and the capital and crew it takes. Carriage is reserved before goods move and is charged in both money and hours.

- Type: a mode declared by the ruleset.
- Parameters: the kinds of leg and street segment it can use, and the places and hours where a city forbids it; load; the capital for one unit, which is goods with a capital role or nothing; crew, by occupation; speed in kilometres a day, by direction on a river; the tariff in base units a tonne-kilometre, by direction, with a second rate for an actor's official traffic; the share of a cargo lost for each hundred kilometres or each voyage; handling, as the time and the charge for a tonne at each change of mode and each relay station; for livestock, which carry themselves, head to a drover, and the loss on the way as a share of the head for each day, which stands also for weight lost. A drove carries its accumulated loss in thousandths of a head, and loses a whole head each time that total reaches one, so a drove of one animal arrives whole or not at all.
- Transfers:
    - goods from the origin's stock into a shipment, and from the shipment to the destination's stock on arrival, with the transit loss to the spoilage account;
    - the tariff, from the shipper to the carrier. For legs that a rural unit's people work, it goes to the rows of households whose hours were used, in proportion to those hours, so that carriage earnings are money those rows can spend. For legs beyond the map, it goes to the outside world. Inside the plane, it goes to the carrier's household or establishment. A carrier's food and a drove's pasture are inside the tariff;
    - handling charges, from the shipper to the handlers;
    - the carriers' hours and the wear of their capital, reserved when the day's carriage is allotted.
- Kept because: the tariffs decide how far each good can come and by which route, which is the shape of the hinterland.
- Sketches: all eight.

#### M22 Route leg

One stretch of a route: a kind, a length, the modes that work it, a season and a capacity.

- Type: leg kinds declared by the ruleset (road, footpath, river, canal, lake, sea). Legs are features of the region layer. Street segments inside the plane carry the same kinds, so that a canal through a town is a segment for boats, and a city with water segments has a second pair of travel tables for carriage by water.
- Parameters: kind, length, direction of flow, the modes allowed, and a multiplier on the tariff; a season, as a mark outside which the leg is closed; points where cargo changes mode, with handling and optionally a depot ([M20](#m20-store)); a work ([M55](#m55-work)) whose condition scales or closes the leg; for a channel that is also a leg, the flow that navigation needs ([M56](#m56-water-network)); the order in which shipments are served when the leg is full.
- Capacity for each month takes one of three forms:
    - a fixed figure, for legs beyond the map;
    - the capital and crews of the carriers who work the leg, with an actor's own fleet and capacity owed to it ([M33](#m33-labour-obligation)) added;
    - for the legs of a rural unit's route, what the unit can field that month: the lesser of its carrying capital and the labour it has left after the month's crop tasks and dues ([M32](#m32-labour-budget)), up to a stated share of that labour, times the mode's load and speed. A mode with no capital is limited by labour alone.
- Transfers: none. It bounds [M21](#m21-carriage-mode)'s.
- Kept because: a remote unit cannot send more than its route carries, a town fed by porters has a ceiling, and closing a leg is one of the design's experiments.
- Sketches: all eight.

#### M23 Gateway and outside market

A gateway is where a route from outside, by road, path, river or sea, enters the plane. Behind a gateway the scenario places outside markets: named places in the outside world, each with a price for each good it buys or sells and a route of outside legs to the gateway. Trade with the outside world is purchase from or sale to an outside market at its price, with carriage on the outside legs paid to the outside world.

- Type: gateways are features of the region layer, and a quay inside the plane may be one. Outside markets are declared by the scenario, with defaults in the ruleset.
- Parameters:
    - gateway: capacity by season; the modes that reach it; the goods open to pass inward and outward, each of which a switch can close, for all origins or for one; a delay in days laid on arrivals from a named place ([M61](#m61-disease)); a cap on the yearly value of trade with a partner. Builder mode's unlimited imports remove the capacity;
    - outside market: its weather region; for each good a selling and a buying price, each fixed, a table by date, or a reference price times a function of that region's harvest factor; the quantity it will sell or take in a year; its outside legs; the terms of payment: the share of the goods' price paid on the day, and the dates on which the rest falls due as a row of the ledger with the outside world as debtor or creditor ([M7](#m7-obligation)). Outside carriage is paid on the day;
    - through traffic: loads a day, by good, mode and season, that enter at one gateway and leave at another and stay the outside world's. They use the legs between and the labour those legs need ([M22](#m22-route-leg)), pay the levies on events along them ([M42](#m42-levy)), and their crews are visitors ([M34](#m34-institutional-household)).
- Transfers:
    - import: goods from the outside world to the buyer's shipment at the gateway; money from the buyer to the outside world, covering the outside carriage and the share of the outside price paid on the day. The rest of the price becomes a ledger row with the outside world as creditor;
    - export: goods from the seller to the outside world; money from the outside world to the seller, the share of the outside price paid on the day less the outside carriage. The rest becomes a ledger row with the outside world as debtor;
    - through traffic: the levies, wages and purchases it pays on the way, from the outside world's account. Its goods are never the city's.
- Owners import what the city has too little of, those who sell it again only when the city's price exceeds the landed cost, tolls and duties included, and export what the city has enough of, or whatever returns more outside where prices move ([M19](#m19-stockholding-rule)). The city's price therefore follows a large outside market's while the gateway is open and wide, and leaves it in a dearth when the gateway is narrow, closed or slow.
- Kept because: the design reports a city's dependence on outside trade, and closing a gateway is one of its experiments.
- Sketches: all eight.

#### M24 Consignment

A standing order by which an actor moves its own goods: from where they are collected to its stores, between its stores, or to an outside market to be sold for it. The quantity is set by the order and not by the price.

- Type: a rule on an actor, attached to a good, an origin (a store of the actor, a levy's collection point, a depot or a gateway), a destination and a route.
- Parameters:
    - the quantity: a quota a year, a share of receipts, or whatever stands above a reserve; the season and number of trips;
    - the carrier: the actor's own fleet, with vessels as capital and crews from an institutional household; carriers hired at the tariff; capacity owed ([M33](#m33-labour-obligation)); or the payer of a levy, up to a stated distance ([M7](#m7-obligation));
    - depots on the way: a target stock at each, and a fund from which a depot buys locally to make up a shortfall, either of which a switch can remove;
    - for an outside market as destination: the agent's commission as a share of proceeds, and where the proceeds are paid.
- Transfers:
    - goods from origin to shipment to destination, without a change of owner;
    - the tariff from the actor to hired carriers, or wages and rations to its own crews; a depot's purchases from its fund;
    - a sale at an outside market: goods from the actor to the outside world, money from the outside world to the actor at that market's price less outside carriage, and the commission from the actor to the agent's household or, where the agent is off the map, to the outside world.
- Kept because: it is how a state feeds a capital and how a lord turns tax rice into money, a run reports deliveries against quota, and a builder sets the quota and the route.
- Sketches: all eight.

### Persons and households

#### M25 Status

A person's legal standing, and the rules by which it changes. A ruleset declares up to six dimensions of status, such as freedom, estate, civic standing, rank and religion, and a person holds one value in each. A status carries flags and keys that other mechanisms read. A transition moves a person from one status to another, alone or with the household, under conditions, sometimes for a payment and sometimes leaving an obligation behind. A household's status in each dimension is its head's.

- Type: a status declared by the ruleset within a dimension, attached to a person; and transitions, each a rule attached to a pair of statuses.
- Parameters:
    - at birth: taken from the mother, the father or the household; or held by a stated share of children whatever their parents' status, among values with their own shares, and found by selection or testing at stated ages (as boys were chosen in a levy for a ruler's service, or a child was recognised as the holder of a religious office);
    - flags: may hold property; may be held under a bond; receives its own wages; may leave its rural unit, lord or master; passes to children or ends with the holder;
    - the districts it may live in, and the occupations and offices open or closed to it;
    - the key it gives to levies, labour obligations, restrictions, distributions and exemptions, whole or at a reduced rate;
    - the body through which its levies and orders pass, where there is one;
    - its share of the population by kind of settlement, for populating a run;
    - what prompts a transition, one of: a yearly rate among the eligible; a payment in money or goods the household chooses to make, or an asset of a stated cost it acquires, as a rung of its ladder; the end of a term in a post, an office, an apprenticeship or an institutional household, of so many years running an establishment of a stated kind for an actor (a ship that carries its grain, a mill), or of so many days' residence in a settlement whose standing includes it, which holds from then on, so that a person who fails another condition makes the transition when they first meet them all; an event of another mechanism (a master's death, a marriage, default on a loan, a sentence at a rate, service in a campaign, or a number of captives taken in campaigns); a competition on a date expression, with a quota of passes, a list of who may enter and a weight for those whose household has reached a rung of its ladder that prepares the transition; a grant by an actor, at a rate or by command; a general act under a switch that moves everyone in a status; the loss of a qualification, such as wealth below a threshold, an office ended, or an occupation taken up that the status forbids on pain of losing it;
    - a transition's conditions: the ages of the parties, a wealth threshold, a status in another dimension, a cap on how many one master may free at death, and the share of cases refused;
    - its payment: the sum or the quantity of a good, who pays, and who receives it, which is a former master, a body, or an actor's fund or stock; for a status an actor sells, the number it sells in a year;
    - its consequences: whether the household follows; whether the person leaves to form a household, stays as a dependant or enters an institutional household ([M34](#m34-institutional-household)); labour obligations ([M33](#m33-labour-obligation)) created, one at most for each labour group and owed by a person of that group; a duty of keep created; a grant of land ([M40](#m40-transfer-of-a-holding)); whether the new status passes to children, once or always; a term after which it lapses.
- Transfers: a status moves nothing itself. A transition moves the payment, from payer to payee, and the person between households, and may create a row of [M33](#m33-labour-obligation), in days of the person's labour group.
- Kept because: it decides who owes which levy, who may take which work or dwelling, who may be sold, and whose wages go to someone else. A transition changes the levies a household owes and the class it can enter, and granting one is an actor's or player's decision.
- Sketches: all eight.

#### M26 Bond

A relation in which a master—a household, an actor or an institutional household—holds a person's labour: slavery, service for a debt, a pledged member of a debtor's family, redeemable bondage. The bonded person is a member of the master's household, or heads a household that lives apart, or is one of [the people of a rural unit](upper-layers.md#rural-units), who live, eat and work there. A person is never a good and has no stock or market price: a sale is an event at a price the ruleset gives.

- Type: a kind of bond declared by the ruleset, attached to a status. Each bond is a row joining a person and a master.
- Parameters:
    - entry: purchase from the outside world, up to a yearly number the scenario gives; birth to a bonded mother; sale by a household of a member or of itself, as a step of its recourse ([M50](#m50-recourse)); default on a loan ([M49](#m49-security-and-default)); a sentence; captives delivered to an actor ([M59](#m59-campaign));
    - the price: a sum by age, sex and skill, or a multiple of the reference day wage of the person's labour group ([M32](#m32-labour-budget));
    - whether the master may sell, bequeath, pledge or hire out the person;
    - whether the outside world may buy, paying in money or in a named good at a gateway, and the share of those sold out who are redeemed or return;
    - the term: none; a number of years; or until the price, with or without the cost of keep, is repaid by the person or kin;
    - who stands for it: the person; or a group of households jointly, who must keep a person in the place, replacing one who dies or is redeemed, a duty that passes to their descendants;
    - whether the bonded person holds property and a fund of money, keeps a household apart, and what that household gives the master, as a share of takings or days under [M33](#m33-labour-obligation);
    - whether children follow the mother.
- Transfers:
    - sale: the person moves from the seller's household, or from the outside world, to the master's, and the price moves from the master to the seller or the outside world. Where a household sells a member, the price goes to that household. Where the outside world buys, the person leaves the map and the price arrives at the gateway;
    - hire out: the wage goes to the master ([M31](#m31-term-of-hire));
    - keep: the person eats as a member of the master's household ([M29](#m29-household-consumption)), or, for the people of a rural unit, [from its stores](upper-layers.md#rural-units), at the master's cost;
    - redemption: the price from the person or kin to the master, which prompts a transition ([M25](#m25-status));
    - at the master's death the bond passes with the estate ([M41](#m41-succession)).
- Kept because: it decides who works without a wage and where the wages of hired-out workers go, and it is how a starving household turns a member's labour into food.
- Sketches: Rome (a quarter of the capital's people; a slave with a fund who runs a shop); France and England (slaves in Mediterranean towns); Babylon (a debt servant free in the fourth year); Aztec (entered by sale of oneself or a child, by debt or by sentence, never by birth). Song, Tokugawa and the outside ruleset have none: their long service for an advance is hire.

#### M27 Class

The design's class: a household's social standing, which governs its dwelling, consumption and make-up. Resident dependants take the class of the household that keeps them.

- Type: a class declared by the ruleset, attached to a household.
- Parameters:
    - precedence, kept apart from income and wealth; grades, and what sets a household's grade (a status of rank, an office, a grade of its occupation);
    - the statuses it sits within;
    - the tests that define it: the head's occupation; a tenure held, by kind and size; wealth above or below a threshold; a status that places a household in it whatever its wealth; or the lack of any occupation or holding;
    - the rule: by birth, in which a household takes its parents' class and leaves it only by a status transition or by losing and regaining a place; or by the tests, tried yearly from the highest precedence down within what the household's status allows. A widow who carries on a craft or holding keeps its class;
    - the dependants its households keep, by kind and number, with any cap;
    - its ladder of wants ([M28](#m28-ladder-of-wants)); the dwellings it seeks, each a building type and a share of one, in order, with any that is held only by grant or with an office, such as a palace, marked so; where it tends to live;
    - its band of wealth, poor to rich, which the buildings built for its households have; and, optionally, the wealth from which a household of the class has a stated richer band, so that a craftsman who prospers can want a better house without leaving the craftsmen's class. A household's band is set yearly, with the tests of class;
    - for populating a run: its share of households by kind of settlement, and the size of its households.
- Transfers: none. A change of class changes the household's ladder and starts its search for a dwelling.
- Kept because: crowding, moving house and the demand for every good above subsistence follow from it.
- Sketches: all eight.

#### M28 Ladder of wants

The ordered list of rungs on which a household of a class spends as far as its money goes, lowest first. When its income falls or prices rise it gives up the highest rung first.

- Type: a list declared by the ruleset, attached to a class, or to a class and grade.
- Parameters. Each rung names a good, a service or a payee, so that the money reaches an establishment, a household, an actor or the outside world, and is one of:
    - a quantity of a need for each adult-male equivalent a day, with the share of the period's spending money the household gives that need before taking a cheaper member;
    - a quantity of a good or flow good in a year;
    - a step of dwelling;
    - a dependant kept, by a term of hire or a bond;
    - an asset: land, a house, a new building ([M65](#m65-private-building)), a rent charge, an office share or a loan made;
    - a payment that buys or prepares a status transition: an apprenticeship premium, schooling, a rank, a freedom;
    - a gift ([M47](#m47-gift-and-offering)); dues to a body.
- For the ladder as a whole: obligatory rungs, which a status or grade must meet before any other, such as the attendants and arms a rank prescribes; the rung up to which consumption is protected before rent, dues and levies are paid; marks on which a rung applies; a renewal mark, on which stated durables are written off and bought again; the rung at which labour is withheld ([M32](#m32-labour-budget)); whether money beyond the top rung is held or lent.
- Transfers: purchases ([M17](#m17-market)); rent and dues ([M42](#m42-levy)); the pay and keep of dependants ([M31](#m31-term-of-hire)) and the price of a bonded person ([M26](#m26-bond)); payments for assets ([M40](#m40-transfer-of-a-holding), [M48](#m48-loan)), transitions ([M25](#m25-status)) and gifts ([M47](#m47-gift-and-offering)). On a renewal mark, goods from the household's stock to the consumption account.
- Kept because: it is where a household's surplus goes, and the order of retreat is what a dearth looks like from inside a household.
- Sketches: all eight.

#### M29 Household consumption

What a household consumes each day: the quantities its ladder gives, scaled by its members' ages and sexes, taken first from its own stock and then bought.

- Type: one rule per ruleset.
- Parameters: the scale, which is the fraction of an adult man's consumption for each band of age and each sex; the form in which a class takes its staple (grain to process at home, flour, bread, cooked food), with a bought form as the fallback when the household lacks the hours for the home recipe ([M13](#m13-recipe), [M32](#m32-labour-budget)); the order of sources, which is the household's own stock, holding its harvest, shares and receipts in kind, and then its market.
- A row of households in a rural unit consumes and buys as its class does. As the design gives, it buys the city's manufactures with what it holds above a target balance, which is a parameter of the row's class. The goods are bought on the city's markets by its ladder ([M28](#m28-ladder-of-wants)), the money goes to their sellers, and they come home on the unit's route at the tariff, as its surplus goes to market ([M21](#m21-carriage-mode), [M22](#m22-route-leg)).
- Transfers: each day, goods from the household's stock to the consumption account. A resident dependant eats in the household that keeps them, and a bonded person of a rural unit eats [in the unit](upper-layers.md#rural-units). A shortfall is recorded as hunger or cold, in adult-equivalent days.
- Kept because: it is who eats, the reference ranges test consumption a head, and the order of retreat in a dear year is what the dearth experiments measure.
- Sketches: all eight.

### Work

#### M30 Occupation and posts

An occupation is a kind of work. An establishment kind, an office or an institutional household declares posts, and for each post the sources from which it may be filled, in order. Hire is one source of four, and an establishment whose posts are all filled without hire pays no wages.

- Type: an occupation, and a kind of establishment, declared by the ruleset. Posts are attached to kinds of establishment, to offices and to institutional households. A kind of establishment, such as a bakery, a tavern or a smithy, also gives the weeks of working capital it keeps ([M13](#m13-recipe)), and is housed in a building of any type that lists it ([M55](#m55-work)). So a bakery is an establishment in a house, unless the ruleset declares a type for the building itself, such as a lord's oven.
- Parameters:
    - for an occupation: the labour groups that may follow it, while the statuses that may follow it are the statuses' own ([M25](#m25-status)); any body whose membership it requires; grades, the years in each, and what the next grade needs (a term served, a fee, a vacant place or capital); the terms of hire it uses;
    - for a post: the occupation; the number, fixed or by scale of output; where the work is done (at the establishment, in the worker's home, away from the settlement); and the sources in order: the operator's own household, with its kin, resident dependants and bonded persons, except [those of a rural unit](upper-layers.md#rural-units), who work there; members of an institutional household the operator keeps; labour owed to the operator ([M33](#m33-labour-obligation)); hire ([M31](#m31-term-of-hire)).
- Transfers: none of its own. Hours reach a post through [M31](#m31-term-of-hire), [M33](#m33-labour-obligation) or [M34](#m34-institutional-household), or from the operator's household through [M32](#m32-labour-budget).
- Kept because: it sets which households can earn at what, and which establishments run when a source of labour is removed.
- Sketches: all eight.

#### M31 Term of hire

The contract under which a person works for another's establishment, household or office and is paid. An occupation may have several. A ration or a place at table given for holding a post is pay; anything given otherwise is a distribution ([M46](#m46-distribution)).

- Type: a term of hire declared by the ruleset, attached to an occupation.
- Parameters:
    - the period: by the day, matched weekly; by the piece or job; for a term, which is a number of days, the span between two hiring marks, the years of an apprenticeship, a term of office or life; or retained, paid by the term and called only on summons;
    - pay, as an obligation ([M7](#m7-obligation)) with components in money and goods; rates by season, with or without food, and by kind of settlement; the share the payer pays short, which becomes arrears;
    - keep: the worker lives in the employer's household as a resident dependant; or eats at the employer's table on days worked; or neither;
    - the advance, as the share paid at the start and to whom (the worker, the worker's parents, whoever supplied the worker); the premium the worker's household pays the employer, and the years of the term it buys off;
    - the payee: the worker's household, the master of a bonded worker, or the employer, who holds the pay until the worker leaves; deductions for goods the employer supplies;
    - days off; whether the worker may leave before the end; a status held for the term;
    - a legal maximum for the pay, and the share of hirings that keep to it, the rest paying the ruleset's wage. Wages are fixed in the first version, so the maximum changes what is paid. Through the stop rule ([M32](#m32-labour-budget)), where a ruleset uses it, it also changes how much day labour a household offers. It creates no shortage of hands, which would need wages that respond to supply;
    - in place of pay, an attached income: the yield of a holding, share or fund tied to the post ([M38](#m38-tenure), [M37](#m37-fund)).
- Transfers:
    - hours, from the worker's household to the employer on the days worked;
    - pay, from employer to payee: for day hire at the end of the day or week, for a term on its dates;
    - keep: goods from the employer's stock to the consumption account as the worker eats. A meal on a day worked lowers the worker's own household's need for that day;
    - the advance, from employer to its recipient, set against later pay; the premium, from the worker's household to the employer;
    - held pay accrues as an obligation and is paid on leaving.
- Kept because: it decides what a household earns in a year, in what, and at whose table its members eat.
- Sketches: all eight.

#### M32 Labour budget

The rule that divides the hours of a household's able members, by labour group, among the claims on them. It runs for a household at each weekly pass, and again when a death, an illness, a move between households or an edit changes the household's position, and monthly for a rural unit.

- Type: one rule per ruleset, with the labour groups as instances.
- Parameters:
    - the labour groups: bands of sex and age, the fraction of an adult's day each can work, and a reference day wage for each, in money, which values a day of labour owed or claimed (Terms). A ruleset that makes no distinction declares one;
    - the order of claims: regular trips; the household's recipes for its own consumption; labour obligations due in the period ([M33](#m33-labour-obligation)); the household's own holding or establishment, with crop tasks on their dates; work contracted by the term or the piece; hire by the day;
    - work open to several labour groups: an hour of any group named counts the same, and the hours used are recorded for the group that gave them. Within a claim, the work open to the fewest groups is met first, and work open to equally many in the order in which the ruleset declares it. Each piece of work is drawn from its groups in proportion to the hours each has left. Each group's part is rounded down to the minute, and the minutes left over are taken one from each group with hours still left, in the order in which the ruleset declares the groups. Where the groups together have too few hours, the work takes them all and falls short. A claim does not look ahead: work open to men and women in an early claim may use men's hours that a later claim needs from men alone, which then falls short while women have hours idle. The order of claims decides which work has first call on the hours, so a ruleset avoids this by placing the claim that needs one group ahead of the other;
    - the stop rule: the rung of its ladder at which a household offers no more day labour, none by default;
    - compelled service: the classes or statuses that must take hire by the year when it is offered;
    - harvest work: the share of a town's day labourers who take field work within a stated distance in the harvest dates;
    - leaving home: by class and sex, the share of the young who leave at a stated age to live as servants or apprentices in another household until they marry;
    - for a rural unit, the same order on the month's hours of each group: dues, crop tasks, carriage of its own goods up to [M22](#m22-route-leg)'s share, craft and piece work, hire outside the unit.
- Transfers: none of its own. It assigns the hours that [M13](#m13-recipe), [M21](#m21-carriage-mode), [M31](#m31-term-of-hire) and [M33](#m33-labour-obligation) move.
- Kept because: it is what makes a labour due, a distant well or a quern cost a household earnings, what makes a village's farming, carrying and spinning compete for the same hands, and a run reports hours without work.
- Sketches: all eight.

#### M33 Labour obligation

Hours of labour, and sometimes the use of animals, carts or boats, owed by a person, a household or a community to an actor or to another household without a contract of hire. The debtor does not choose it, and where anything is paid for it the rate is not the wage. One mechanism covers a town's days of labour, a freed person's days for a patron, labour services on a lord's land, a watch, drafted office, the relay duty of villages on a road, and armed service. Each obligation is a row of the ledger in days of a labour group.

- Type: a rule declared by the ruleset, attached to its source and to the creditor's use. Rows are created by the rule each year, or by an event.
- Parameters:
    - the source: a standing rule on a status, on residence in a jurisdiction, on membership of a body or on a holding under a tenure, with which it passes; or an event (a status transition, a loan to be repaid in work, a grant);
    - the base: each person of a labour group and status; each household; each holding, by area, assessment or frontage; each head of a capital good (a yoke of oxen, a horse, a boat); each member of a body; or a community, which owes a total and allots it by rotation or by a key (adult men, assessment, frontage, band);
    - to whom: an actor, an office, or a household (a lord, a former master, a lender);
    - the use: a named establishment or holding of the creditor (a demesne, designated fields, a palace kitchen); a work or its upkeep ([M55](#m55-work)); a post that is a duty (a watch, a fire brigade, an unpaid office, [M36](#m36-office)); carriage on a leg or for a consignment; armed service ([M59](#m59-campaign));
    - how much: days or nights a year for each unit of the base; a turn of so many days every so many days; what a stated task needs, divided over the base; a call set by the creditor's need, up to a cap; an extraordinary call, with a yearly chance and a length;
    - with what: persons alone, or with the capital goods named;
    - a duty of keep in place of hours: an animal of the creditor's placed with the household, which feeds it from its own stock and makes good its death, with relief from named dues in return;
    - when: the season in which it may be called, the marks on which it may not, and a task's own dates;
    - exemptions and reduced rates: by status, class, age, sex, the make-up of the household, an office held, or the same service owed to another creditor. Where a household owes, an exemption by person covers it only if every member of the labour group owed is exempt, and it then owes nothing;
    - commutation: none; into money or a good at a price a day, at the debtor's choice, at the creditor's, or wholly, by a grant or switch; by a substitute the debtor hires; whether the creditor spends the proceeds on hire for the same use;
    - during service: no keep; a ration from the creditor for each day; or a fare below the wage ([M21](#m21-carriage-mode)'s official rate, for carriage);
    - default: days not served are carried as arrears, fined ([M42](#m42-levy)), or forfeit the holding ([M38](#m38-tenure)).
- Transfers:
    - hours, from the debtor's labour budget to the creditor's use on the days called, with the days of any capital goods. These hours leave the budget ahead of the household's own holding and of hire, so the household earns fewer day wages. [M13](#m13-recipe) cuts any crop task that they fall on;
    - a ration, as goods from the creditor's stock eaten that day; a fare, as money from the creditor to the worker's household;
    - commutation, as money or goods from debtor to creditor, and where the creditor hires in its place, wages to those hired;
    - a substitute's day wage, from the debtor to the substitute's household, and the substitute's hours to the use;
    - within a community nothing moves but the assignment of turns.
- A commutation that reaches households who never owed the labour is a direct levy ([M42](#m42-levy)) under a switch. Labour laid by an overlord on an actor is a call of [M45](#m45-remittance), and where the overlord or the place that owes is outside the map the hours cross its edge as [M45](#m45-remittance) gives.
- Kept because: it is the main levy of two sketches, it costs the debtor earnings and harvest that a run reports, it staffs works and establishments that pay no wages, and its days, season and commutation are decisions.
- Sketches: all but the outside ruleset.

#### M34 Institutional household

The design's household of non-kin, kept by an actor that houses, feeds and sometimes pays its members: a garrison, a court, a religious house, a hospital, a school, a gang of public slaves. Its members are labour the keeper can direct. It is present always or on a schedule, which covers a travelling court, a lord's alternate residence and a gathering of visitors. It has no class.

- Type: a kind of institutional household declared by the ruleset. Instances are authored households in the city document, each with a keeper and a size, or are generated at a rate.
- Parameters:
    - the keeper, which may be seated outside, or none for a gathering of visitors who pay their own way; the building type; places, as a fixed number, a number for each thousand residents, or a number for each unit of what it serves;
    - members: statuses, labour groups and occupations, and animals it keeps, such as horses or dogs, which need food; whether their families live with them as attached households, which remain ordinary households;
    - admission: hire ([M31](#m31-term-of-hire)); a status transition, such as ordination or enlistment ([M25](#m25-status)); a bond ([M26](#m26-bond)); a test of need (the sick, the old, the destitute) up to the places; a cohort, which is a share of the young of a status taken at a stated age for a term of years, as into a young men's house, a temple school, a novitiate or a ruler's service; a fee paid by the entrant, for board for life; recruitment, at a yearly rate by age and status with a bounty, a multiplier in dearth, entry by sentence, and a quota where it is compulsory;
    - stay and exit: a term, life, or until recovery or death at stated rates; where a leaver goes (back to the household, a new household here, another settlement, bound service) and with what bounty or grant of land ([M40](#m40-transfer-of-a-holding));
    - residence: full, or in part, with members eating at home;
    - support: rations and pay ([M31](#m31-term-of-hire)) by sex, age and rank; goods bought at market, issued from the keeper's stores, taken by compulsory purchase ([M43](#m43-compulsory-purchase-and-sale)) or grown on land attached to it; an endowment ([M37](#m37-fund));
    - work: the occupations its members follow, and whether the keeper may assign them to any of its establishments, works and duties;
    - presence: permanent; on dates or marks (law terms, a session, an examination year); at a frequency and length of stay drawn each year; or on a fixed cycle, such as alternate years. With it go the settlements it visits and passes through; the standing part that stays at a place all year; its lodging, which is the keeper's own buildings, rooms rented by the night ([M42](#m42-levy)) or hosts who owe it for so many persons and days; and its funding, which is the keeper's fund here, a remittance from the keeper's fund elsewhere ([M45](#m45-remittance)), or money the visitors bring from the outside world.
- Transfers: persons in and out, through the outside world or between settlements where it travels; rations and pay from keeper to members; the keeper's purchases; fees from entrants' households to the keeper; members' hours to the keeper's establishments, works and duties; money from the outside world's account to visitors or keeper on arrival, where the funding is outside.
- Kept because: a garrison, a court or an abbey is a block of demand that buys or is issued its food, a town's trade differs in the years its lord is away, its members are labour, and a builder states its size and where it sits.
- Sketches: all eight.

### Corporate actors

#### M35 Corporate actor

The design's corporate actor: a body that owns property, receives levies, fills offices, keeps institutional households and pays for works. A ruleset declares kinds of actor, each a set of powers any of which may be absent. An actor with members is called a body. Its members are the practitioners of occupations, the holders of a status, the holders under a tenure in a place, all the resident households of a place, or households that join by choice, so that a craft, a merchant company, a village, a ward, a group of ten households and a fraternity are all bodies.

- Type: a kind of actor declared by the ruleset. Instances are features of the document's actors layer, authored or generated at a rate. A kind of body is attached to occupations or a status and a jurisdiction, or to a place and a tenure, and one is authored or generated for each such place.
- Parameters:
    - members: none (a ruler, a state, a lord, a religious house, a trust), or households by the rules of a body below;
    - jurisdiction: districts, blocks, rural units, markets, gateways and legs, less any precinct of another actor inside them. A place may lie in several jurisdictions for different matters, and may have no actor of its own, being run by another's offices;
    - partners: two actors that hold one jurisdiction jointly, with shares of every receipt;
    - the overlord, which confirms its head, receives its remittances ([M45](#m45-remittance)) and may step in when it is in deficit;
    - the band of wealth that buildings built for it have;
    - the seat: on the map, with funds of its own; or outside. Then its receipts go to the outside world's account, and its offices, institutional households and works on the map are paid from that account by rule, whatever the city's balance;
    - what it has: funds ([M37](#m37-fund)), offices ([M36](#m36-office)), institutional households ([M34](#m34-institutional-household)), establishments, holdings ([M38](#m38-tenure)) and, for a ruler or lord, the family household its fund supports;
    - whether the kind needs an overlord's authorisation, with a switch that dissolves those without it;
    - priors: instances for each thousand households, by kind of settlement;
    - for a body:
        - membership: whether practice of the occupation requires it; open, or a fixed number of places, each a share that passes with its holder's establishment by sale or inheritance and may state a quantity of an input, with a switch by which an actor scales the places or quantities; whether members' tenants are shut out; smaller groups within it (fives, tens) that guarantee their members; for a body joined by choice, the rung of the ladder at which a household joins ([M28](#m28-ladder-of-wants)), a household being free to belong to several;
        - what an empty place in a fixed number does ([Rules of a body](ruleset.md#rules-of-a-body));
        - entry: years of apprenticeship, and apprentices to a master; entry by descent or by purchase; whether the transfer of a holding to a newcomer needs its consent, and the share refused. Its entry fee, dues, fee to enrol an apprentice, share of a sale price and fines are levies paid to the body or to another actor ([M42](#m42-levy));
        - ranks; its head, wardens and register, which are offices ([M36](#m36-office));
        - rules of work: night work forbidden and days closed ([M2](#m2-working-time)); whether its search reaches non-members;
        - a status that membership confers ([M25](#m25-status)); a privilege of trade ([M12](#m12-restriction));
        - land: whether it is the superior of its members' holdings, which their tenure states ([M38](#m38-tenure)); [M38](#m38-tenure)'s regrant rule applied by its head to a holding in hand; a general reallotment of the arable among members by lot every so many years; the common rights its members hold and their stints, which the rights state ([M16](#m16-common-right)); whether it lets land it does not need;
        - joint liability: the levies, dues, loans and duties it answers for as a whole, each of which names it; the key by which it apportions them (assessment, frontage, heads, wealth), which [M42](#m42-levy) reads; whether the other members make good a member's failure; and what the defaulter then owes. Its duties include a watch, which is a labour obligation allotted by its own key ([M33](#m33-labour-obligation)), goods supplied at an actor's price ([M43](#m43-compulsory-purchase-and-sale)) and a levy in its product, each of which may be commuted by its own rule;
        - its expenses, shared among members by the key ([M42](#m42-levy)), and its spending on a hall, feasts, a priest and an almshouse ([M37](#m37-fund)).
- Transfers: everything an actor receives and pays passes through a fund. A body adds rent of land it lets, from the lessee to its fund; commutation money, from members through the body to the actor; and, under joint liability, money or goods from the other members to the creditor by the key. The defaulter owes the body the same amount or forfeits the holding to it. Reallotment moves holdings and nothing else.
- Kept because: a builder authors each one, and which actor has which jurisdiction decides where every levy goes. For a body, limits on entry decide who can become a master or hold land in a place, joint liability spreads one member's failure over the rest, and a builder decides whether a town has sworn crafts and whether villages and wards are bodies.
- Sketches: all eight.

#### M36 Office

A post of an actor that carries one of its functions: heading it, collecting, assessing, judging, keeping its stores, commanding an institutional household. It is a post ([M30](#m30-occupation-and-posts)) filled and paid by rules that plain hire does not cover.

- Type: an office declared on a kind of actor. Its holder is a person.
- Parameters:
    - number: for an actor, or for each ward, district or so many households of its jurisdiction;
    - eligibility: status, class, assessment band, membership, sex, age, a lower office already held;
    - filling: appointment by the actor's head or its overlord, of a resident or of a person from outside, whose household arrives with the appointment and leaves at the end of the term ([M62](#m62-movement-of-persons-and-households)); a draw for a term among the eligible, weighted by precedence and wealth, with no voting modelled; rotation among members; draft by band in rotation, which is a duty post of [M33](#m33-labour-obligation); inheritance, with or without the overlord's confirmation; or a holding ([M38](#m38-tenure)), which may be sold, divided or let to a bidder;
    - term: months in rotation, a year, a term of years, life, or at pleasure;
    - pay, as a term of hire ([M31](#m31-term-of-hire)): a salary, fees for each act, a share of what the office collects, an attached income, or nothing;
    - obligatory spending: a least sum of the holder's own money to be spent in the term on a stated purpose (games, a service, feeding the body's meetings), with an allowance from the fund;
    - liability: whether the holder makes good from his own property a shortfall in what the office collects or keeps. Every levy, remittance and duty that names an answerable office refers to this rule;
    - what it does: the levies it collects, the assessments it makes, the household or store it keeps, the court whose fines it takes;
    - a status that holding it confers ([M25](#m25-status)).
- A place that nobody eligible can be found for stays empty until the next occasion to fill it. What its holder would pay or do is not owed ([Unfilled places](ruleset.md#unfilled-places)).
- A status closed to the office can end it ([Offices](ruleset.md#offices)).
- An entry fee, by size of settlement, and a fee to the overlord for confirmation are levies on an event, and a yearly charge on the office, paid to the overlord, is a direct levy ([M42](#m42-levy)).
- Transfers: pay, from the fund to the holder; obligatory spending, as purchases by the holder's household, with the allowance from the fund; a liability, from the holder to the fund; the holder's hours to the office.
- Kept because: pay for offices is a charge the design names, entry fees and obligatory spending are most of one sketch's town budget, and a drafted office with liability ruins the households it falls on.
- Sketches: all eight.

#### M37 Fund

An account of an actor with its own balance of money and stocks of goods, the revenues assigned to it, a list of charges met in order, and rules for a surplus and a deficit. A state's treasuries, a revenue tied to one expense and an endowed trust are all funds.

- Type: a fund declared on a kind of actor. A restricted fund may also be created during a run, by a gift ([M47](#m47-gift-and-offering)) or a bequest ([M41](#m41-succession)).
- Parameters:
    - revenues assigned: named levies or a share of one, dues and rents of holdings, the takings of establishments, remittances, the dues of a body that households join by choice, gifts, loan charges;
    - charges in order, each a fixed sum, a sum a head, a share of revenue or what remains, some of them only a limit on what is paid ([Funds](ruleset.md#funds)): the pay of offices; the support of an institutional household and an allowance to the family household; the upkeep of named works ([M55](#m55-work)); a remittance ([M45](#m45-remittance)); debt service ([M48](#m48-loan)); a distribution ([M46](#m46-distribution)); purchases for a stock ([M19](#m19-stockholding-rule)); spending on a mark, which is the purchase of stated goods and services used that day (games, a festival); building; gifts;
    - restriction: the purposes are fixed and the fund's holdings cannot be sold; or the fund and its revenue last for a term and one stated work;
    - the surplus rule, as steps in order: hold a reserve up to a target, in money, in all or for each resident, or in a stock; pay down debt; build; buy holdings or rent charges ([M40](#m40-transfer-of-a-holding), [M48](#m48-loan)); lend; widen stated charges; pass the rest to another fund;
    - the deficit rule, which is a recourse list ([M50](#m50-recourse)).
- Transfers: a loan between funds of one actor, and its repayment; the allowance, from the fund to the family household; spending on a mark, as purchases ([M17](#m17-market)) whose goods go to the consumption account that day; a gift, from the fund to named households or to the outside world. Every other charge is a transfer of the mechanism named, paid from the fund.
- Kept because: it is the design's circuit for corporate actors, tying a revenue to an expense decides what is paid when money is short, and a run reports charges unmet.
- Sketches: all eight.

### Holdings

#### M38 Tenure

The terms on which a holder has an object: from whom, for how long, with what rights, in return for what, and on what conditions it is lost. A holding may be held of another holding, which gives chains (owner, head tenant and occupier) and lets one city be a patchwork of superiors. A harvest is credited to the occupier ([M13](#m13-recipe)), and everything owed upward is a due ([M42](#m42-levy)).

- Type: a kind of tenure declared by the ruleset. Holdings are rows of the document's holdings layer, and run state once a run changes them. The object of a holding is a parcel; a dwelling or a part of a building, down to a room, measured in floor area; an area of one land kind in a rural unit, where one row stands for all the holdings of one tenure and class, with their number and area; a facility or place of business on another's land; an office or a share of one, counted in days of the year, or a place in a body; or the right to collect a levy, or to make and sell a good in one place, for a term.
- Parameters:
    - who may hold: statuses, kinds of holder (a household, an actor, a member of a named body) and kinds of object. The tenures open to a status are stated here and nowhere else;
    - the superior: none; whoever holds the holding it is held of, as a landlord is the superior of a lease; a kind of actor; or joint superiors with shares;
    - the term: for ever and heritable; for a number of lives; for years from a start mark; at the superior's will; while an office or service is held; by the night. Also what the holder keeps at the end: nothing, or a share of the object, as in a lease to plant;
    - rights, each a flag: to sell, to divide (with a floor of area, assessment or frontage), to sublet, to pledge, to leave by will, to give the holding up, and whether a creditor may seize it;
    - what it is held for, any of: dues ([M42](#m42-levy)); a service, which is a rule of [M33](#m33-labour-obligation) that passes with the holding; an office, whose post goes with it; membership of a body;
    - for an office or share, its income: a portion of stated goods from the actor's stock for each day of the share, the yield of land that goes with it, or a share of what the office collects;
    - capital the superior supplies (seed, a plough team, a flock, a boat), returned in number at the end, with the losses allowed in a year and who makes good the rest;
    - who bears the upkeep of buildings and the levies charged on the object: the holder, the superior, or a creditor in possession;
    - forfeiture: arrears of dues for a number of terms; disuse or absence for a number of years; service not done; the end of the office; death without a qualified heir; the superior's act, under a switch. Also whether a substitute holds it for an absent holder;
    - the regrant rule for a holding in hand: to the heir, for a charge ([M42](#m42-levy)), with a share refused; to the member of the body with no land or the least; to one who will do the service; let at the tenure's due, lowered by steps to a floor while it stays vacant; to the highest bidder for a term; open to any taker after a number of years, under a switch; or kept and worked by service, by hire or by a lessee;
    - kinds of owner, for a holding by an ordinary household, which the city document leaves open: whether the household occupies the object or lets it to others, as a private landlord does;
    - priors: the share of each kind of object under each tenure, by kind of settlement; the shares owner-occupied, let by private landlords and held by institutions; the share of a superior's land in hand.
- Transfers: capital, as goods from the superior's stock to the holder's at entry and back in number at the end. A shortfall is owed as an obligation; an office's portion, as goods from the actor's stock to the holder on the days of the share.
- Kept because: it decides who takes a harvest or a rent, who can be put out of a dwelling or a field, and which households have land at all. A builder states who holds what, and an actor or player regrants.
- Sketches: all eight.

#### M39 Assessment

A number attached to a holding or a household, stated in a good or in money, set by a survey and unchanged until the next. Sums of it are kept for each holder, each body or rural unit, and each actor. Dues, levies, labour obligations, offices and rank read it in place of the real yield or wealth. A census is a survey.

- Type: one rule per ruleset. The numbers are facts of holdings and households in the document, and run state after a survey.
- Parameters: the denomination; the survey rule, which is area times a rated yield by land kind and grade, the holding's value ([M40](#m40-transfer-of-a-holding)), or a household's wealth, movables included, each read as it stood at the end of the last completed year; when a survey is made (never again, every so many years by kind of settlement, or by command or switch) and its cost in officers' days; the years after which new land is added; a second, official figure for an actor, fixed by its overlord, that sets what the actor owes upward; bands of a holder's total, by kind of settlement, with a band for no assessed property. Under a survey of wealth, a household's assessment is its assessed wealth. A community's total fixed at a past assessment and unchanged since is the total of an apportioned levy ([M42](#m42-levy)), not a parameter here.
- Transfers: none.
- Kept because: it fixes who bears how much of every levy laid on land or wealth, the gap between it and the real crop is income no levy reaches, and a survey is an actor's or player's decision.
- Sketches: Rome (a provincial census; an order's property qualification), France (a village's sum shared by assessed wealth), England (quotas that have lost their survey), Song (household grades), Tokugawa (fields rated in rice).

#### M40 Transfer of a holding

The events by which a holding passes from one holder to another: sale, grant, reversion to the superior and regrant, forfeiture to a creditor ([M49](#m49-security-and-default)), and succession ([M41](#m41-succession)). A holding has no market and no moving price: a sale is an event at a value the ruleset's price rule gives.

- Type: one price rule and one order of first refusal per ruleset, conditions of sale on kinds of tenure, and grants declared by the ruleset.
- Parameters:
    - the price rule: a sum for a unit of area, by kind of object, its state (built, ruined, bare) and kind of settlement; or so many years' purchase of the holding's net return in the last completed year. The result is the holding's value wherever another mechanism needs one;
    - who may buy: whoever may hold under the tenure, by its statuses and kinds of holder ([M38](#m38-tenure)), where it gives the right to sell; whether in parts, by its right to divide;
    - sellers: a household at the selling step of its recourse ([M50](#m50-recourse)), an estate with no heir who can hold, an actor by its deficit rule, a household that has moved out of a home it owns, and, a stated share each month, the owners of vacant lots, ruins and buildings that have stood empty for a stated number of months, except one who is building there or means to build a home there, unless the work has stopped for want of money. Buyers: a household at an asset rung of its ladder, an actor by its surplus rule;
    - matching: offers and bids are gathered monthly within a settlement or rural unit and resolved as the design resolves competing claims, after those with first refusal (kin, neighbours, or both in order);
    - conditions: the consent of the superior, with the share refused, by tenure, or of the body, by its rule of entry ([M35](#m35-corporate-actor)); a licence from its overlord where the buyer is a corporate actor, by tenure and under a switch;
    - grant: a holding of land passes without price from an actor's land in hand, or from land an act has made (a foundation, a reclamation), to a household, under a stated tenure: by rank at a foundation, on discharge, for deeds, with an office, or to whoever made the land. A discharge or deeds is the occasion of the institutional household or transition that names the grant. A holding in hand let, sold to a bidder or opened to a taker is regranted ([M38](#m38-tenure)), not granted;
    - what goes with it: its dues and charges, its service, its membership, and the holdings under it.
- Transfers: the holding, from one holder to the other; the price, from buyer to seller; any levy on the event ([M42](#m42-levy)). In a rural unit a sale moves area between rows.
- Kept because: the passing of land from those who lose it to those who gather it is a result the sketches ask a run to show, and a builder or player grants.
- Sketches: all eight.

#### M41 Succession

The rule that divides what a household head leaves: holdings, money, goods, bonded persons, shares, claims and debts. It runs on the design's monthly calendar when a head dies or a household ends by death, and in part when a child marries.

- Type: rules declared by the ruleset, by status or class for the estate as a whole and by tenure for a holding, the tenure's rule coming first.
- Parameters:
    - shares: the spouse's, or that of a child of a stated status, as a share held for life that then reverts or as support the other heirs owe; the children's, to the eldest child or eldest son whole, to sons equally, or to all children, with an extra share for the eldest; a free part, which goes to actors and purposes by the class's preferences ([M47](#m47-gift-and-offering)) and may free bonded persons ([M25](#m25-status));
    - portions in life: what a child takes at marriage, counted against the child's share, and whether it stays the wife's own and passes to her children; a payment by the groom's household to the bride's at a marriage, as a rung of its ladder;
    - holdings: passed whole to one heir, or divided among the heirs into measured parts, which are areas of land and parts of a building by floor area, down to the floor of the tenure's right to divide ([M38](#m38-tenure)). Parcel boundaries and frontages change only by a command under [M54](#m54-building-rule); whether the heirs first hold the estate undivided, as one household, for a number of years or until a yearly chance of division falls;
    - the heir: an age or an ability to serve; the superior's approval, with the share refused; adoption where there is no child, at a rate, of a younger son of another household of the same status or of a daughter's husband, who moves to the adopting household;
    - minority: the superior takes the holding's net revenue until the heir is of age, a right it may sell for a sum; or a share is left to the widow and the rest held by a substitute;
    - no heir: to the superior, the body, the ruler or a former master; and a superior's claim on the goods of an unfree person who leaves no heir living in the household;
    - debts: whether they pass to the heirs in full or only as far as the estate goes;
    - division in life: the yearly rate at which households above a stated assessment band divide among their sons.
- Transfers: money, goods, holdings, bonded persons and ledger rows from the estate to the heirs' households and to the actors named; a portion, from the parents' household to the new one; a payment at a marriage, from the groom's household to the bride's; an adopted heir, from the heir's household to the adopter's; during a minority, the holding's net revenue to the superior; any levy on the event ([M42](#m42-levy)).
- Kept because: over generations it cuts houses into rooms and land into strips or keeps holdings whole, it moves property to institutions, and it decides which new households start with land.
- Sketches: all eight.

### Levies and transfers

#### M42 Levy

A sum of money or goods owed by rule to a payee, at a rate on a base, on a date or at an event: the design's rents, dues and levies. They differ in the base, of which there are four.

* A due is a levy on a holding. Whoever holds it owes it, to the superior or to a third party, and it passes with the holding at a sale or a death. Rent, a quit-rent, a share of the crop, a rent charge, a tithe and a land tax are all dues.
* A direct levy is a recurring or occasional sum owed by each liable person, household, establishment or office-holder, on a base that the payer carries.
* An apportioned levy is a total owed by a community as a whole and divided among its members by a key. The community answers for the total, so a member's failure, an exemption or a fall in numbers raises what the rest pay.
* A levy on an event is taken when an event of another mechanism occurs: goods pass a point, enter a market, are sold or cross a gateway; a person is sold or changes status; a holding or an estate passes; an office or a body is entered; goods are processed at a facility.

- Type: a levy declared on a kind of actor, over its jurisdiction. A due may also be a rule on a tenure, which puts it on every holding of that tenure, or a single charge on one holding. Each term it creates a row of the ledger whose debtor is the holding. The debtor of an apportioned levy is a community with a body: a body, a town or a ward. Where the liable households of a jurisdiction have no body, the payee's officers divide the total, each household is the debtor of its own share, and arrears fall only on households. A levy on an event is attached to the event and a place: a leg, a gate or bridge on a street segment, a market, a gateway, a facility or a jurisdiction.
- Parameters:
    - the levy terms, common to every base:
        - the payee and its fund; joint payees with shares; or a household or office-holder to whom the receipts are assigned;
        - the denomination, media of settlement, conversion and place of delivery ([M7](#m7-obligation), [M8](#m8-rate-table)), including a payee that may demand another listed good at its own rate, and a denomination that differs by the land kind assessed;
        - surcharges: a share added for loss, for collection, or for a named fund;
        - who is liable, keyed to status, class, assessment band, residence and the make-up of the household, with exemptions and reduced rates on the same keys, and exemption for those who owe the same levy to another actor;
        - when: date expressions or a window of dates; under a switch; or on an occasion, which is an event the scenario raises, such as a date it sets or a life event of the ruler's family, a yearly chance, or a step of a fund's deficit rule;
        - a rate the payee may set each year within bounds;
        - collection, in one of four ways, which may differ by kind of settlement and change under a switch: by the payee's officers, at a cost in their pay ([M36](#m36-office)); by a farmer. The farmer holds the revenue for a term as a holding ([M38](#m38-tenure)) let to a bidder for a fixed sum set as a share of expected receipts, keeps what it collects, and meets a shortfall from its own money or owes it, secured on sureties ([M49](#m49-security-and-default)); by the liable community through its head, with or without joint liability ([M35](#m35-corporate-actor)); or by the payer, who delivers to a named place;
        - compliance: the share of the liable base that pays;
        - remission: by the year's assessed loss above a threshold, judged by inspection each year or not at all for a term; by decay, when a community's households fall below a share of their number when the sum was fixed; under a switch ([M3](#m3-switch)); by an act ([M51](#m51-remission));
        - arrears: carried in the ledger, with [M49](#m49-security-and-default)'s remedies, and who answers for them: the payer, the body or the collector;
    - for a due:
        - the amount, one of: a fixed sum or quantity for the holding; so much for each unit of area by land kind and grade, of frontage, or of stock supplied; so much for a dwelling by kind of building, share of it and kind of settlement, which is the design's rent; a rate on the holding's assessment ([M39](#m39-assessment)); a share of each harvest by crop, and of wool and young animals, taken at the field in a stated order among the shares; a share of the holder's net receipts from the holding, for dues that pass up a chain; a rate on another due of the holding, which may not lead back to itself;
        - terms, as date expressions, with the amount stated for the term; in advance or in arrears, and the share paid on entry;
        - the payee: the superior, a named actor or household, or joint payees with shares; whether the payee's side can be sold or left by will;
        - collection: delivered by the payer to a named place, up to a distance, or taken at the field by the payee; the cost of collecting, as a share;
        - years of exemption for a new holding, such as reclaimed land; liability and exemption by the status of the holder or occupier;
        - whether a fixed due is reduced by the year's assessed loss. By default it is not, and the tenant bears the year;
        - for a charge created by sale ([M48](#m48-loan)): the years' purchase, whether the holder may redeem it for the same sum, and the years of vacancy or ruin after which it lapses;
        - arrears: a penalty, and the number of terms after which [M49](#m49-security-and-default)'s remedies apply;
    - for a direct levy:
        - the payer, which is a person by age and sex, a household, an establishment of a kind, a member of a body, or the holder of an office or benefice;
        - the base and rate, which is a sum a head, a sum by the household's band, a rate on its assessment ([M39](#m39-assessment)) or on its movables, a rate on its year's income, flat or graduated, a rate on the assessed value of an office's income, or a sum for an establishment or for each unit of its licensed quantity;
        - incidence, which is every payer each term, or a yearly chance for each payer with a mean sum, which expresses the fines of a court or a body;
        - what payment gives, which is nothing, relief from other named dues, or the licence without which the establishment may not work;
    - for an apportioned levy:
        - the total, which is a sum or quantity fixed for each community in the document or scenario, a sum fixed at a past assessment and unchanged since, a rate set each year on the community's assessed total ([M39](#m39-assessment)), which grows as new land is added, or the amount a stated charge of a fund needs this term;
        - recurrence, which is each year, or only when granted by a switch or an occasion, and in how many instalments;
        - the key, which is heads, households, assessment, frontage, band or wealth, in one level or two (quotas by ward, then by household);
        - who assesses, the members at no cost or the payee's officers;
        - for a community with a body, its key and whether the rest make good a member's shortfall or the community falls into arrears are the body's ([M35](#m35-corporate-actor)). Of the levy terms, remission for decay matters most;
    - for a levy on an event:
        - an event of goods: passage of a point; entry to a market, or sale there; a sale anywhere in the jurisdiction, at retail, at auction or wholesale; a crossing of a gateway, by direction; the first sale of a product (a cloth sealed, a block of metal stamped); the use of a facility that works a recipe on the user's own goods ([M13](#m13-recipe));
        - an event of persons: the sale of a person ([M26](#m26-bond)); a status transition ([M25](#m25-status)); a marriage, for a status that owes a fine on it; admission to a body or enrolment of an apprentice ([M35](#m35-corporate-actor)); entry to an office, or its confirmation ([M36](#m36-office));
        - an event of holdings: a sale; succession by a direct heir, by a collateral heir, or by any; the entry of a new tenant; acquisition by a corporate actor; an estate or a legacy passing;
        - the base and rate: a sum for a load by mode of carriage, or for a boat; a sum for a unit of weight, a piece or a volume, by good; a share of the value at the city's price; a share of the goods themselves; for holdings, the price, the value of the estate or legacy, a year's due, a year's revenue, a customary sum, or one head of the holder's best stock;
        - a schedule by good, by direction and by the payer's status; exemptions by kinship and by size of estate;
        - the payer: carrier, seller, buyer, entrant or heir;
        - whether it is taken again at each station on a route;
        - for a facility, the binding rule: the households or establishments of the jurisdiction that must use it, and the share that comply;
        - at a gateway, a further share of the cargo that the actor buys by compulsion ([M43](#m43-compulsory-purchase-and-sale));
        - whether it is granted for a term and a stated work, and so paid into a restricted fund ([M37](#m37-fund)).
- Transfers: every levy moves money or goods from the payer to the payee's fund on the due date or at the event, pays the collector's wage or share, and leaves arrears as rows of the ledger. Each base adds its own:
    - a due: a fixed due, as money or goods from the holder to the payee at each term, with carriage as [M7](#m7-obligation) gives it; a share at the field: at harvest it goes from the occupier's crop to the payee's stock at the field, before anything is carried, and the payee moves it ([M24](#m24-consignment)); a share of net receipts, as money from the lower holder to the higher after each term's collection. A due lost to vacancy moves nothing and is reported;
    - a direct levy: in a rural unit it is computed for each row of households;
    - an apportioned levy: money or goods from each member to the community's fund by the key, and from it to the payee. Where the community has no body and so no fund, they go from each member straight to the payee as its officers divide the total, with arrears on each member. The make-up payments of joint liability ([M35](#m35-corporate-actor)) are also transfers, as are arrears of a member to the community and of the community to the payee;
    - a levy on an event: money, a share of the goods, or the animal from the heir's stock, from the payer to the payee's fund at the event and place. A toll or duty is part of the landed cost that owners weigh before importing or sending goods ([M19](#m19-stockholding-rule), [M23](#m23-gateway-and-outside-market)); a fee in kind at a facility enters [M18](#m18-price-rule)'s derived price; a tax on a sale is paid on top of the price or out of it, by the payer named.
- Kept because: rent is in the design's circuit for every household, and the dues and taxes of land are where a region's harvest goes. A direct levy is the poll tax, the licence, the dues of a body and the fine, and it falls on households with no land. An apportioned total is fixed, so the load on a household moves with the community's numbers and wealth, which a run reports as the heavy quota of a shrunken town. A levy on an event is where towns and states take money from trade, it changes which route and market a good uses, and on land it is what makes a holding dear for a body that never dies. Every rate, grant and remission is an actor's or player's decision.
- Sketches: all eight for a due. A direct levy: all but Aztec, whose tribute "was not paid by heads". An apportioned levy: France, England, Babylon, Tokugawa, Aztec, the outside ruleset. A levy on an event: all eight, Tokugawa only for holdings and membership.

#### M43 Compulsory purchase and sale

An exchange that one party cannot refuse, at a price the actor sets. The actor takes goods and pays below the market, late or not at all; or it hands goods over and is owed its own valuation.

- Type: a rule on an actor, attached to a good, to those who must supply or take it, and to a place of delivery.
- Parameters:
    - the direction: the actor buys, or the actor sells;
    - who: owners of a stock of the good within a distance of a named place; the rural units of a jurisdiction, by quota; households by band; the members of a body, through its head; producers bound to deliver their whole output ([M44](#m44-monopoly-of-a-good)); importers at a gateway, for a share of each cargo; or every household, for a set quantity it must buy;
    - the quantity: a yearly quota; what an institutional household or a stock of the actor needs; or a share;
    - the price: a share of the market price; a sum from a rate table; for a monopolised good, which has no market price in the territory, the posted price or a share of it ([M44](#m44-monopoly-of-a-good)), read on the day of delivery; or nothing, for hospitality owed in kind for a stated number of persons and days;
    - payment: in advance, on delivery, or after a delay; the share never paid; the medium, which is money or a claim payable at a named place in money or in a named good. For a sale, payment on delivery or by a later date ([M48](#m48-loan));
    - the place of delivery and who bears the carriage;
    - when: standing; while an institutional household is present ([M34](#m34-institutional-household)); during a campaign ([M59](#m59-campaign)); under a switch;
    - commutation: a yearly or monthly sum in place of the duty, which is then a direct or an apportioned levy ([M42](#m42-levy)).
- Transfers: goods from the supplier to the actor's stock or institutional household, with carriage; money from the actor's fund to the supplier, when the rule says, or a claim created in the ledger; for a sale, goods from the actor's stock to the taker and money from the taker to the fund; commutation money.
- Kept because: it supplies garrisons and courts at the cost of those nearby, a run reports the gap between its price and the market's as a levy, and its price and delay are an actor's decisions.
- Sketches: all but Tokugawa and the outside ruleset.

#### M44 Monopoly of a good

An actor has the sole right to sell a good in a territory, and posts its price there. The good has no market price in the territory.

- Type: a rule on an actor, attached to a good and a territory, which is a jurisdiction. It sets the good's price rule to posted ([M18](#m18-price-rule)).
- Parameters:
    - supply: producers bound to deliver their output at a procurement price, with quotas ([M43](#m43-compulsory-purchase-and-sale)), less what they hold back, which is the leak's first source; the actor's own establishments; or a share of imports;
    - the channel, one or more of: shops the actor runs; licensed merchants, who pay the actor for a stated quantity, in money or with a claim, collect it at the works and sell it within a territory ([M12](#m12-restriction)); licensed makers, who must buy a monopolised input of their recipe from the actor; a franchise, the right to make and sell in one place, let for a term to a bidder ([M38](#m38-tenure));
    - the posted price, one for each territory, a city lying in one territory for a good. A charge or a relief by the buyer's band is a levy or a distribution of its own ([M42](#m42-levy), [M46](#m46-distribution));
    - a set purchase, which is a compulsory sale of [M43](#m43-compulsory-purchase-and-sale) at the posted price, its quantity stated there;
    - the leak: the monopoly is a restriction on selling the good ([M12](#m12-restriction)), which states the share that complies and the factor on the price for the rest. Only the leak's source is stated here: output held back before procurement, or the outside world.
- Transfers:
    - procurement: goods from producers to the actor, money from the actor to producers;
    - carriage to shops, as a consignment ([M24](#m24-consignment));
    - sale: goods from the actor's shop to the household, money from the household to the actor's fund at the posted price. A shop short of stock rations it as a market does;
    - licence: money from the merchant to the fund, goods from the actor's stock to the merchant at the works, and then the merchant's own sales;
    - input: goods from the actor to the licensed maker, money to the fund at the posted price;
    - franchise: the fixed sum from the holder to the fund;
    - leak: goods from the source to the household, money to the source at the posted price times the factor.
- Kept because: it is the largest money revenue of one sketch, it sets what every household pays for salt or drink, and the price is an actor's or player's decision.
- Sketches: Song (salt, ferment and village wine shops), England (the continental variant, salt bought only at royal storehouses at a price that includes the tax).

#### M45 Remittance

A standing transfer between two actors, between an actor and the outside world in either direction, or from an actor's fund to its own establishment in another place, for which nothing is given in return. It is not tied to a holding, as [M42](#m42-levy)'s share of net receipts is.

- Type: a rule declared on a pair of kinds of actor, payer and payee, either of which may be the outside world.
- Parameters:
    - the amount: a sum fixed for ever; a quota for each named revenue; the assessed total of named levies, the collecting actor bearing any shortfall; what was collected, less a share; a share of named receipts; a sum for each unit of the payer's official assessment ([M39](#m39-assessment)); a table of dated quantities from the scenario, scaled by the origin's harvest factor where they are goods; or an occasional call for money, goods or labour, with a yearly chance and a size;
    - what it stands for, and so what ends if it stops: levies the payer now collects for itself; a duty of service; a grant of standing ([M52](#m52-standing)); tribute;
    - the denomination, dates and delivery ([M7](#m7-obligation)), with carriage by the payer's people where the rule says ([M24](#m24-consignment));
    - its place among the charges of the payer's fund;
    - arrears: carried; the office that answers for them; and the remedy, which is that the overlord replaces the payer's officers, reduces the sum on petition at a stated rate, or withdraws what was granted.
- Transfers: money or goods from the payer's fund to the payee's. To the outside world, they go to its account and nothing returns. From it, goods arrive at a gateway as the payee's stock, carried onward as a consignment, and money arrives in the payee's fund. A call for labour moves hours ([M33](#m33-labour-obligation)). If the hours are owed to a payee outside, the days leave the labour budget of the payer's households and nothing returns. If they are owed by places outside, a gang arrives for the term as an institutional household ([M34](#m34-institutional-household)), fed as the rule says.
- Kept because: it is where a provincial town's taxes go and where a capital's income comes from, a fixed remittance grows heavier as a town shrinks, and a run reports a settlement's fiscal balance with the outside world.
- Sketches: all eight.

#### M46 Distribution

A transfer of a good or of money from an actor to eligible households, at a price that may be nothing, recurring or on an occasion. The eligible are the holders of places on a capped list, or all who meet a test of need or rank, as far as a stock or a budget goes. What is given for holding a post is pay ([M31](#m31-term-of-hire)), not a distribution.

- Type: a rule on an actor, attached to a good, a need or money, an eligible population and a distribution facility.
- Parameters: the good and its form (grain, bread, cooked food), or a sum of money; the quantity for a place or person in a period, with a fraction for a child; the days of collection; the price; eligibility by status, sex and age, residence, rank, or a test of need (a class, a household with no earner), with classes excluded; the form, which is a list with a cap, a vacancy rule (by lot among eligible applicants, or to an eligible member of the late holder's household first) and a flag for whether a place can be sold or left by will, an open distribution up to the stock on hand, or a budget in money with which the actor buys the good each period; when it is open, which is always, on stated marks, on an occasion as [M42](#m42-levy)'s levy terms define one, or while a switch is on; the facility and its catchment, with the household's trip spread over the period.
- Transfers: goods from the actor's stock at the facility to the household's stock; money from the actor's fund to the household, for a grant of money; money from household to actor where there is a price; the actor's purchase ([M17](#m17-market)) where it buys to give; the hours of the household's trip.
- Kept because: it feeds households the market does not, it draws migrants, and its list, ration and price are an actor's decisions.
- Sketches: all eight. Babylon's rations are pay, and its distributions are of food at festivals.

#### M47 Gift and offering

A transfer from a household to an actor, to other households or to the outside world, for which nothing is owed in return. Its occasion is a rung of the giver's ladder, the free part of an estate or the duty of an office.

- Type: a kind of gift declared by the ruleset, with a recipient rule.
- Parameters:
    - the kind: an offering of stated goods bought at a market, with the share used up in the rite; alms or a collection in money; a payment for a rite (a funeral, a memorial); an endowment, which is money or a holding that founds or adds to a restricted fund with a purpose; a benefaction, in which the giver pays for a work, a building or an event of an actor, or for a measure under a trigger ([M3](#m3-switch)); a feast, in which goods are bought, eaten by guests and given to them, and which may confer a status ([M25](#m25-status)); a lasting gift, which the recipient holds and never spends;
    - the occasion: a mark; a birth, marriage or death; an office; a vow, at a yearly rate;
    - the recipient: the body the household belongs to by religion and residence; kinds of actor by the class's shares, for a free part; named classes of household, for a feast;
    - the amount: the rung's quantity, a share of the last year's income, or a share of the estate;
    - what the recipient does with it: pays it into a named fund; feeds its institutional household; or divides it among the holders of its offices by their shares.
- Transfers: the giver's purchase ([M17](#m17-market)); the share used in the rite, from the giver's stock to the consumption account; the rest, as goods or money, from the giver to the recipient's fund or stock; a holding, from the giver or the estate to the fund ([M40](#m40-transfer-of-a-holding)); a feast's goods, to the consumption account and to the guests' stocks; an endowment's money, from the fund to the seller of the rent charge or holding it buys.
- Kept because: it is the income of temples and parishes and the source of most public building in one sketch, and it is where a rich household's surplus leaves its estate for good.
- Sketches: all eight.

### Credit and deficit

#### M48 Loan

Money or a good handed over now against a larger return later. One mechanism covers a loan of seed grain repaid at the threshing floor, a state's loans to farmers, a price left owing on a sale, a perpetual rent charge sold for a capital sum, and a loan no one can refuse.

- Type: a kind of loan declared by the ruleset, attached to kinds of lender and borrower. A loan is rows of the ledger: the principal and the charge.
- Parameters:
    - the lender: households of a class whose ladder lends its surplus; an actor from a fund or a stock ([M19](#m19-stockholding-rule)); a seller, for a price left owing; a dealer or agent, against goods to come;
    - the borrower and the occasion: a household at the borrowing step of its recourse ([M50](#m50-recourse)); a buyer, for the share of a price not paid down; an actor under its deficit rule; or a party compelled, in one of two directions. An actor that lends may assign loans to households by assessment band, who must borrow and repay with the charge. An actor that borrows may take from each assigned household a sum by band or a share of its balance, which it then owes. What an actor may borrow by force in a year, or issue as notes that pass as claims on it, is bounded by data: a rate, and a cap on the amount it owes as a multiple of its yearly revenue. What it lends by force is bounded by its fund, and by a cap on the total of such loans outstanding as a multiple of its yearly revenue;
    - reach: lender and borrower in the same settlement or rural unit, or tied as landlord and tenant, dealer and client;
    - what is lent, in which denomination, and a cap by the borrower's assessment band, security or income;
    - the charge: a rate on the loan for its term, whatever the term's length, or a rate for each period; by denomination; nothing unless the loan runs past its date; a higher rate once overdue;
    - the term: to a harvest anchor; to a date or a settlement mark; to the dates of a levy; to the arrival of a named shipment, with the loan void or not if the cargo is lost; none, where the charge is paid each term for ever or until redeemed; or the life of the lender;
    - repayment: in the denomination; in another good at a rate table, at the debtor's choice; in days of labour in a season, which creates a row of [M33](#m33-labour-obligation); or out of an income assigned to the lender, who receives it first;
    - the security it requires ([M49](#m49-security-and-default));
    - relief: where the assessed harvest of the borrower's land falls below a threshold, the loan stands over to the next harvest with no charge for the year;
    - its class for remission ([M51](#m51-remission)): subsistence, trade or public;
    - after a default, the years for which the lender refuses that borrower.
- Transfers: the principal, as money or goods from the lender to the borrower, or on a sale the goods, with the unpaid price as the principal; repayment with the charge, from borrower to lender, at the due date or by terms, or in labour through [M33](#m33-labour-obligation); for a charge sold on a holding, the capital from buyer to holder, a due created on the holding ([M42](#m42-levy)), and the capital back if it is redeemed; for a loan forced on borrowers, the principal from the actor's fund to each assigned household, which owes it with the charge; for a loan forced on lenders, money from each assigned household to the actor, which owes it. The charge is created as a row and is never money until paid.
- Kept because: in two sketches it is how grain passes from those who have it to those who have run out, lending is a revenue of temples and of a state, and whether an actor lends is a decision.
- Sketches: all but Rome.

#### M49 Security and default

What stands behind an obligation, and what the creditor may do when it is not met. It applies to any row of the ledger: a loan, a due, a levy in arrears, a price left owing.

- Type: rules declared by the ruleset on kinds of obligation, held on the row.
- Parameters:
    - the security, one of: none; the coming crop of a holding; a holding charged but left with the debtor; a holding handed to the creditor, who has its use and yield in place of the charge and bears its levies, while the debtor may stay on as tenant and redeem it for the same sum within a term; goods placed in the lender's store for a term; the labour of a member of the debtor's household in place of the charge ([M26](#m26-bond)); a claim, or stock in another's store; an income assigned; the guarantee of a group ([M35](#m35-corporate-actor)) or of named households;
    - the order in which a debtor offers securities, and what may not be pledged (a flag of the tenure; persons of a status);
    - the sum lent as a share of the security's value;
    - on default, after a number of days or terms, the steps the creditor may take, in order: a penalty; payment by the guarantors, who then hold the claim; seizure of the debtor's goods at a valuation, where allowed; keeping the pledge, with or without return of any excess; taking a member of the household, or the debtor, into service ([M26](#m26-bond)) for a term of years after which the debt is void, or until the sum is repaid; eviction, for a dwelling's rent; forfeiture of the holding to the superior, for its dues or service; or nothing, where the debtor cannot be compelled;
    - whether a pledged or bound person may be sold on.
- Transfers: possession of a pledged holding to the creditor and back on redemption, its yield going to the creditor meanwhile; pawned goods to the lender's store and back; on default the holding, goods or person to the creditor, and the row struck out or reduced by the valuation; a guarantor's payment to the creditor, with a new row from debtor to guarantor; a bound person's hours to the creditor's household.
- Kept because: it is the path by which land and labour pass from debtors to creditors, which the sketches treat as the main social change a run should show.
- Sketches: all but France and the outside ruleset.

#### M50 Recourse

The ordered list of things a household or a fund does when it is short of food or money. The design gives a household one sequence, arrears and then eviction or leaving; a ruleset may put steps before those two. The deficit rule of a fund is a list of the same form. Each step is defined by another mechanism.

- Type: a rule declared by the ruleset for a class of household, or for a fund of a kind of actor.
- Parameters:
    - a household's steps, in order, each with its threshold (days of food in store, an obligation past due for so many terms): draw on a reserve; sell stock ([M19](#m19-stockholding-rule)); give up rungs ([M28](#m28-ladder-of-wants)); borrow, by kinds of loan in order ([M48](#m48-loan)); pledge, in [M49](#m49-security-and-default)'s order; let obligations fall into arrears, in a stated order of creditors; sell a holding or part of one ([M40](#m40-transfer-of-a-holding)); send a member into service for an advance ([M31](#m31-term-of-hire)); bind a member or itself ([M26](#m26-bond)); move to a lesser dwelling; leave ([M62](#m62-movement-of-persons-and-households));
    - what leaving does to debts: struck out after a number of years, the creditor keeping any pledge;
    - for a row of households in a rural unit, the spread of their holdings about the row's mean, from which the share of the row at each step follows;
    - a fund's steps, in order: draw the reserve; borrow from a named fund of the same actor; cut charges from the end of the list; lower the places of an institutional household ([M34](#m34-institutional-household)); leave upkeep unpaid, which decays the work ([M55](#m55-work)); sell stock early; pay offices and members short ([M31](#m31-term-of-hire)); leave purchases unpaid ([M43](#m43-compulsory-purchase-and-sale)); press those in arrears to it ([M49](#m49-security-and-default)); call for officers' obligatory spending ([M36](#m36-office)); raise a rate or a conversion rate within stated bounds ([M8](#m8-rate-table)); switch on an extraordinary levy ([M42](#m42-levy)), after a delay and with a share refused where it needs consent; borrow, or take a forced loan ([M48](#m48-loan)); sell a status, up to a yearly number ([M25](#m25-status)); sell rights or holdings ([M40](#m40-transfer-of-a-holding)); fall into arrears to its overlord; draw on its overlord or the outside world, which is recorded; remit what it cannot collect;
    - in Scenario mode, which steps act and which raise a finding for the player.
- A step yields money when its own mechanism pays and not before: a sale of stock when a buyer takes it, a loan on the day it is made, a sale of a holding at the month's matching ([M40](#m40-transfer-of-a-holding)), a levy as far as it is paid in money, and not what falls into arrears or arrives in goods until those are paid or sold. Money a fund receives can be spent from the next day, so that no fund's charges on a day depend on the order in which other funds settle that day. What is offered at one step is not counted again at another. A charge unmet on its due date is arrears in the ledger from that day, whatever steps are still in train, and later proceeds meet arrears in the order of the list.
- Transfers: none of its own.
- Kept because: a run reports the households at each step, by class, which thresholds turn into findings; the list decides whether a dearth ends in arrears, in tenancy, in bondage or in flight; and each step of a fund's list is a decision a player can take.
- Sketches: all eight, Rome and the outside ruleset with the design's own sequence for households.

#### M51 Remission

An act of an actor that strikes out stated kinds of obligation in its jurisdiction and may undo what default has already done. Only Babylon needs it in full. The general case is any cancellation of debts by decree.

- Type: a rule on an actor, attached to a jurisdiction. The act is an event, journalled as a change of switch is, and in Scenario mode a command.
- Parameters:
    - what prompts it: a new ruler; a count from [M50](#m50-recourse) above a threshold (the share of households with a member in service for debt or a pledge lost), which is a condition of a trigger ([M3](#m3-switch)); dates a scenario gives; a command; and the least number of years between acts;
    - effects, each on or off: loans of stated kinds and classes are void; arrears of stated dues and levies owed to the actor are remitted; persons bound for debt go free ([M25](#m25-status)'s general act), and households that stand jointly for a bond are released ([M26](#m26-bond)); holdings forfeited or sold in distress since the last act return to their former holders, with or without a sum paid to keep the sale; one term of stated dues is forgiven;
    - the statuses and places it covers;
    - what is recorded for it: a holding forfeited or sold at the selling step of recourse carries the name of its former holder, and in a rural unit the area and the row it left, until the next act. The record follows the holding through later sales, successions and divisions, and a return goes to the former holder's household or its heirs. Where a holding has been sold in distress more than once since the last act, it returns to the earliest former holder recorded, and the later records are struck out with it.
- Transfers: rows struck out of the ledger, with no money moving; bonded persons back to their households; holdings back to their former holders.
- Kept because: it is the ruler's answer to the debt that [M50](#m50-recourse) counts, its cost falls on lenders and on the ruler's own receipts, and a player can decree it.
- Sketches: Babylon (six edicts in the south in sixty years). The Aztec sketch's general release of 1505 is a partial case.

### Settlements and works

#### M52 Standing

A named bundle of rules that a place holds. A settlement's rank is the set of rights it holds or of offices kept in it, never a quantity. A standing is a switch ([M3](#m3-switch)) whose value is held for each place: instances of other mechanisms are conditioned on it, and gaining or losing it switches them for that place. A kind of settlement, the key of priors and of many parameters, is a named set of standings.

- Type: a standing declared by the ruleset, with the kinds of settlement defined as sets of them. A place is of the first kind, in the ruleset's order, whose standings it holds every one of. Which place holds which is a fact of the document, and run state once a run changes it.
- Parameters:
    - scope: a settlement, a district or ward, or a rural unit, and whether building outside the wall is covered;
    - what it switches, each defined elsewhere: an actor and its offices, or offices and institutional households that another actor places there; levies abolished, capped, fixed or created, and levies replaced by one yearly sum; markets and fairs with their days and privileges; the civic status of residents and the transitions that residence gives; the tenures and statuses allowed; for a district, whether goods are sold on any frontage or only at a market, and the hours of trade; a duty, with the privilege that pays for it;
    - a protected radius, within which no second market may be granted;
    - the grantor, any overlord who must confirm, and the grantee: a body of residents, a ruler or lord, a ward, or no one;
    - how it is gained: by petition at a price, which is a lump sum or a yearly sum for ever; by the grantor's rule, when the place's registered households or revenue pass a threshold ([M3](#m3-switch)); by foundation ([M53](#m53-foundation)); by the presence of a work in condition, such as a wall, a quay or an endowed temple; by scenario date or command;
    - what it requires: other standings, a least number of households, or enough households of a class to fill its offices;
    - how it is lost: revoked by the grantor or an overlord, by command, by scenario or after a number of terms of arrears; lapsed, when its offices go unfilled, its market draws no sellers for a number of years, or the work it rests on fails; or ended when an overlord removes the actor that holds it, with the households attached to that actor ([M62](#m62-movement-of-persons-and-households));
    - in Scenario mode, which grants are the player's to seek or to give.
- Transfers: the lump sum, from the grantee's fund or from its members by an apportioned levy ([M42](#m42-levy)), to the grantor's fund. The yearly sum is a remittance ([M45](#m45-remittance)).
- Kept because: it decides which levies, offices, markets and statuses a place has, a builder states it, and buying a charter or granting a market is a player's decision.
- Sketches: all eight.

#### M53 Foundation

The act by which an actor makes a new settlement, district or village: a layout, a package of terms and a way of peopling it. It is a command in Scenario mode, a dated event of a scenario, or in Builder mode a request to the generator.

- Type: a foundation template declared by the ruleset, attached to kinds of founding actor.
- Parameters:
    - the founder, partners with shares, and an agent: an office paid by a holding free of dues, the headship of the place with a share of its fines, or the right to a facility;
    - the land: the founder's own in hand, bought at [M40](#m40-transfer-of-a-holding)'s value, or taken, in which case those who held it lose their holdings and are admitted as settlers or not;
    - the layout, as priors for the generator ([M63](#m63-prior)): a grid module or none; the lot unit (a house plot, a garden, a measure of arable); quarters by status, with lots sized by rank; sites reserved for a market place, a temple or church, the founder's house, camps and offices; or streets and reserved sites alone, with no lots;
    - the package: the tenure and dues of a lot, the standings the place begins with, years of exemption, and the years within which a lot must be built on or revert;
    - the founder's outlay: the works it must build ([M55](#m55-work)) and the land it must clear ([M14](#m14-land-use));
    - settlers, by one or more of: an open offer, which adds the package's terms to the pull on migrants ([M62](#m62-movement-of-persons-and-households)); discharge from an institutional household, with a bounty or a lot by rank; a quota of households laid on each existing body, filled by volunteers and settled as a body of its own; holdings assigned for service, or free lots given to invited trades; a dated movement the scenario gives;
    - allotment: by lot, by rank or in order of arrival, as grants ([M40](#m40-transfer-of-a-holding)).
- Transfers: the price of land, to its former holders; the outlay, as [M55](#m55-work)'s; holdings by grant; households by [M62](#m62-movement-of-persons-and-households); bounties from the founder's fund.
- Kept because: founding a village or a town is the first act of a builder or player, and a run reports whether it filled and what it returned.
- Sketches: all eight, England and the outside ruleset for resettling deserted land.

#### M54 Building rule

The rules of a jurisdiction on what may be built and how plots and buildings may be altered. Validation reads it and reports breaches as findings; the generator reads it as priors; commands in Scenario mode are allowed, refused or charged by it; and the fire and contamination fields read the materials it permits.

- Type: a rule declared by the ruleset, attached to an actor's jurisdiction or to a standing, and keyed to street rank and the holder's status.
- Parameters:
    - limits on new building: height in metres or storeys by street rank; the roof and wall materials allowed; forms allowed to a status (an upper storey, a tiled roof, a number of bays); the share of a plot that may be covered; a form required on a street front, such as a portico; the least gap between buildings, or a ban on shared walls, which the spread of fire reads ([M58](#m58-hazard)); uses barred within a boundary, such as burial inside a town; the least distance of a cesspit from a boundary; the equipment a household or ward must keep against fire;
    - changes of plot, each a command, allowed or not, with any consent, fee or fine and its payee: dividing a plot, down to a least frontage; joining plots; building on the back of a plot; turning a plot to garden; building out over a street; building outside the gates or on field land at a town's edge, and whose jurisdiction that then lies in; making ground from water; demolition, with or without security to rebuild;
    - encroachment, off by default: on streets of a rank, the width lost in a decade where it is tolerated, the floor, the yearly fee for each metre of frontage, and the cost of a clearance; on other public ground, such as a market place, the share that may be built over, with the same fee and clearance;
    - after a hazard: rebuilding as before, or a replanning in which streets are widened, strips cleared as firebreaks and kinds of holder moved, with or without compensation;
    - the share of builders who comply.
- Transfers: fees, fines and licences, from the holder to the actor ([M42](#m42-levy)); compensation, from the actor to a holder; the purchase of required equipment ([M17](#m17-market)).
- Kept because: it yields findings, it sets how a town burns and the effective width of its streets, and an actor or player decrees it.
- Sketches: all eight.

#### M55 Work

A built thing with a cost to build, optional yearly upkeep, a condition and an effect: a wall, gate, aqueduct, conduit, canal, weir, dyke, drain, pavement, road, bridge, quay, temple or public building. An ordinary building is a work whose keeper is whoever its tenure names. A work loses condition, and its effect with it, only when its yearly upkeep is unmet.

- Type: a kind of work declared by the ruleset, as a building type, as open ground on a parcel, or as a property of a street segment, a leg, a fortification or a water feature, or at a point, as a cesspit is. Works are features of the document.
    - A building type is the kind of a building that stands on a parcel, from a cottage to a temple. Open ground, such as a market place or a cemetery, stands on a parcel without a building, and houses the kinds of establishment it lists. A kind of work that stands along a line or at a point, such as a wall, tower, gate, bridge, well or fountain, is declared here too.
    - A ruleset declares separate types only where the simulation treats the buildings differently, in what they house, hold or cost. A difference of look alone, such as a region's manner of building, belongs to the tileset. A difference of material belongs to the building, within what its type allows.
    - A building known by name, such as a city's palace or gaol, is a building of a general type with its name in the gazetteer. The ruleset declares no type for one building.
- Parameters:
    - for a building type: its storeys, as a least and a most; the roof and wall materials it may have, with the default for a building whose own the document does not give; the dwelling shares it may be divided into ([M27](#m27-class)); the kinds of establishment it may house ([M30](#m30-occupation-and-posts)), and in which of its shares; its stores ([M20](#m20-store)); and the capacity of any flow good it provides ([M10](#m10-flow-good)). The build cost, the fire and contamination fields ([M57](#m57-ground-field), [M58](#m58-hazard)) and the years to ruin read a building's own materials, and the building rule limits them ([M54](#m54-building-rule));
    - build cost for a unit (a metre, a square metre, a cubic metre of earth, a building): goods, and days of labour by occupation, with the most that can be built in a season. No sum of money is a cost of its own: money is spent as the price of goods bought, the wages and rations of labour hired, or the price of a job let to a contractor, which covers the goods and labour the contractor supplies;
    - optional upkeep for a unit in a year, in goods and labour, or as a share of the build cost;
    - condition, in thousandths: for a work with yearly upkeep, its fall in a year, in proportion to the upkeep unmet; the labour and goods that restore it; the level below which the effect is scaled down and the level at which the work has failed; for a building, the years to ruin by material. A ruin is a state of its plot, with a value of its own ([M40](#m40-transfer-of-a-holding)) and a lower cost to rebuild;
    - effects, any of: the capacity of a source or channel ([M56](#m56-water-network)); the capacity, modes and travel time of a street segment or leg, or its closure ([M22](#m22-route-leg)); the capacity of a gateway; mitigation of a ground field ([M57](#m57-ground-field)); protection of a tract from a hazard ([M58](#m58-hazard)), and a condition of that tract that land kinds read ([M14](#m14-land-use)); enclosure, which sets inside and outside for priors and places the gates where tolls are taken; housing for an office, institutional household, establishment, store or market; a standing that rests on it; a harm to another place, which is a share of a source's capacity taken from the outlets below or a rise in the flood chance of a named tract; or none. Each effect is whole while the work's condition is at or above the level of scaling, and falls in proportion to nothing at the level of failure. Housing is what a building type lists, and a standing, a trigger ([M3](#m3-switch)) or a land kind that rests on a work reads its condition in its own declaration;
    - the keeper: a fund of an actor, and optionally the fund of another kind of actor where there is none of the first, a restricted fund, or a toll granted for the purpose; those it serves or fronts, by an apportioned levy or by labour on the same key; each holder, for the stretch along the holder's own land; the holder or tenant of a building; or no one;
    - sources of labour, in order: the keeper's institutional household; labour owed ([M33](#m33-labour-obligation)), fed or not; hire by the day or by the job, which includes a contract with a builder's establishment; hire of the hungry under a trigger ([M3](#m3-switch)). Sources of goods: the keeper's stock, purchase, compulsory purchase ([M43](#m43-compulsory-purchase-and-sale)), or a levy or call in kind ([M42](#m42-levy), [M45](#m45-remittance));
    - who starts it: a command; a feature the scenario marks as planned, with its builder; the private building rule ([M65](#m65-private-building)); the building step of a fund's surplus rule, which takes planned works in order; or a benefactor ([M47](#m47-gift-and-offering)). In an assessment nothing is started or carried on, as the design gives: upkeep is paid, a fund's surplus rule passes over its building step to the next, a benefaction for a work is held by the fund it was given to, and a foundation dated by the scenario does not occur ([M53](#m53-foundation)).
- Transfers: goods, from the builder's or keeper's stock to the production account; hours from workers hired, owed or assigned, with their wages and rations; the price of a job, from the fund to the contractor. When upkeep is unmet nothing moves and condition falls. A work that stops for want of money stands unfinished.
- Kept because: walls can be a charge for corporate actors, a deficit rule can leave upkeep unpaid, and a run reports a failed bridge, a silted canal or a ruined house.
- Sketches: all eight.

The [drawing of a failed work](presentation.md#works-and-revisions) follows its physical stage and the route's passage state. Loss of effect alone does not remove the work.

#### M65 Private building

How a town grows and shrinks without commands. Holders build, extend, divide and join ordinary buildings, or let them decay, according to whether each kind of dwelling is short or in surplus in a district. A household that finds no empty home to suit it, and has the money, builds one. Households open establishments where a district is poorly served. The scenario or the player sets the frame (streets, building rules, water and markets), and the town fills it in.

- Type: a rule declared by the ruleset, applied at each monthly pass to each district of the plane. It does not run in an assessment.
- A building's band: where the ruleset declares bands of wealth ([M27](#m27-class)), a building has the band of the household or actor it is built for. One built to let has the band of the households that are to live in it, by floor area, the poorer on a tie. It keeps that band for as long as it stands, whether its residents grow richer or poorer and whether it is divided, repaired or given another storey. Two buildings joined have the band of the one with more floor area, the poorer on a tie. A building that replaces a cleared or ruined one is a new building.
- A kind of dwelling is a building type and a share of it and, for a whole building where there are bands, a band. So rich households that find only poor houses empty are a shortage of rich houses, and the houses left by those who move up can become a surplus of poorer ones. A floor or a room has no band of its own, since a building such as an insula houses rich and poor together.
- Parameters:
    - shortage: for each district and kind of dwelling, the households looking for that kind that have found neither it nor the same in a richer band ([M62](#m62-movement-of-persons-and-households)), against the dwellings of that kind standing empty, averaged over a stated number of months. A looking household counts once, in the first district of its search, and an empty dwelling counts against it only if it is large enough for it by the rule of [M62](#m62-movement-of-persons-and-households);
    - the payback test: a holder builds a kind of dwelling when its rent, at the occupancy the district's shortage leads it to expect, repays the build cost ([M55](#m55-work)) within a stated number of years. Rents are fixed by the ruleset, so a kind whose rent can never repay its cost is never built privately;
    - who builds: the kinds of holder whose tenure allows building ([M38](#m38-tenure)), which are households of stated classes, paying from money above a rung of their ladder ([M28](#m28-ladder-of-wants)), and actors, paying from a fund's building step ([M37](#m37-fund)); whether a builder may borrow ([M48](#m48-loan)); and whether a tenant may build on a rented plot, as Tokugawa's ground tenants did;
    - where, in the ruleset's order of preference, each only where the building rule allows it ([M54](#m54-building-rule)): dividing an existing building into more dwellings; a vacant lot; the back of a plot; an added storey; dividing a plot; building over the street or on public ground; and lots along the roads outside the gates. The generator places the building, by the priors for its district ([M63](#m63-prior));
    - building for oneself: the classes whose households build a home to live in, and the ways they may do it, in order of preference: on a vacant lot that the household holds or buys; or in place of a building that it buys and then clears. It does not clear a home it already owns, but sells it when it moves. Only a household whose home does not suit it does so, once it has looked for a stated number of months ([M62](#m62-movement-of-persons-and-households)) and its ladder reaches a step that is the whole of a kind of building that households build for themselves and that may house any establishment it runs in its home. It builds the dearest such step, large enough to hold it if a building of the kind can be, even if it also reaches a dearer rented floor, and it does so before it builds to let, so money put aside at one rung for either goes to its own home first. The payback test does not apply, since it does not build for the rent. It begins when two things hold:
        - the money set aside at its ladder's rungs for a house or a new building ([M28](#m28-ladder-of-wants)), with any loan it may take, covers the price of the lot or building ([M40](#m40-transfer-of-a-holding)), any levy on the sale that the buyer pays ([M42](#m42-levy)), any fee for clearing it and the build cost;
        - its wealth afterwards, with the new home at its value, does not drop it to a lower class;
    - while it builds: from the start it no longer looks for a home or counts towards a shortage, and the money is kept for the work. It stays in its old home until the new one is finished. If it loses that home, it looks for one to rent until then. The finished home is its own, and no one else may claim it. Until then it counts towards the household's wealth at what has been spent on it and its plot;
    - a builder that runs short of money: the money kept for the work is spent on other things only when the household's other money has run out, and then before it borrows, pledges or sells anything ([M50](#m50-recourse)). If the work stops for want of money ([M55](#m55-work)), the building stands unfinished, and the household looks for a home again from that day if its own does not suit it. It takes the work up again if it has the money for what remains and has not found a home. While the work is stopped, the plot counts towards the household's wealth, and is priced in a sale, as bare ground. The household may offer it for sale as it may a vacant lot, and a buyer may finish the building for the cost that remains, or clear it;
    - what may be cleared for a new home: a ruin, or an ordinary building with no band or one poorer than the household's. The household buys the whole of it from an owner who sells. Its plot must take the type sought, in a district where the household's class tends to live, and the building rule must allow the demolition ([M54](#m54-building-rule)). A ruin is taken first, then an empty building, then the one of least value. Whether a building with sitting tenants may be cleared is a parameter. Where it may, they are displaced ([M62](#m62-movement-of-persons-and-households));
    - surplus: when dwellings of a kind have stood empty in a district beyond a stated share for a stated number of months, what holders do, with the share of each: stop paying upkeep and let the building decay ([M55](#m55-work)); join it to a neighbour; rebuild it as a kind that is short, such as fewer and better houses or a row of cottages to let; or clear the plot to garden or yard;
    - new establishments: an establishment of a kind opens where the households of a district go further than a stated distance to that kind, by the estimate that [Travel](travel.md#other-establishments) gives, or where a market is short of its goods. It is opened by a household whose members follow the occupation ([M30](#m30-occupation-and-posts)) and that has the capital, in empty premises or in a new building. The test is the payback test, with the establishment's expected takings in place of rent.
- Transfers: as [M55](#m55-work)'s for building, from the household's money or the actor's fund; a loan, as [M48](#m48-loan)'s; the price of a lot or of a building to clear, with any levy on the sale, as [M40](#m40-transfer-of-a-holding)'s. A building left to decay moves nothing. Joining, dividing and clearing change holdings ([M38](#m38-tenure)) and geometry, and move nothing except a fee or fine under [M54](#m54-building-rule).
- Kept because: it is how a town fills in, spreads and empties, and a run reports its housing by district: dwellings built and lost, dwellings standing empty, and households not housed as they want to be, by band. It is also how a town that grows richer comes to look it, one building at a time.
- Sketches: Babylon (empty plots built on, a neighbour's house bought and joined, old houses levelled and built over); France (lots divided, the backs of plots built on and let, building out over the street and into the market place, suburbs outside the gates); England (plots joined, empty plots turned to gardens, rows of small houses left to decay, institutions rebuilding as fewer and better houses or as cottages to let); Rome (houses divided into shops and flats, houses joined, building over the street and onto public land, insulae and warehouses built by investors and let); Song (rows of bays built to let by officials, monasteries and rich commoners, shop fronts opened in ward walls, suburbs outside the gates); Tokugawa (householders filling the backs of their lots with row houses to let, ground tenants building on rented lots).

#### M56 Water network

Sources, channels and outlets through which a daily flow of water is allotted. An outlet is a facility, whose capacity in the flow good the network sets, or an area of irrigated land, whose crop reads the water it received. A lone well or spring is a network of one source and one outlet.

- Type: kinds of source, channel and outlet declared by the ruleset. A network is features of the water layer and the region, with an owner. A source or headworks may lie beyond the plane.
- Parameters:
    - sources: capacity in m³ a day by month, times the year's factor for the source ([M15](#m15-harvest-variation)), so that in a low year the outlets served last go short first; whether the water is fit to drink; for a well, the depth to water, a fact of the town; a cistern is not a source. Its rain is credited once, to its stock ([M10](#m10-flow-good));
    - channels: works ([M55](#m55-work)) whose capacity follows their condition; the share lost, in a fixed part and a part that falls with the staff posted to the network, in posts for each thousand m³; water passed between channels; whether the channel is also a leg for boats, and the flow navigation needs ([M22](#m22-route-leg));
    - for an outlet that is a facility, whether households fetch the good there. They do at a fountain, and not at a pipe into a bath or a tank that feeds fountains;
    - the allotment among outlets: by classes of priority (public basins and baths, institutions, private grants); in order from the head; by fixed shares; and in a short year by turns;
    - a private grant: to a holding, for a fee or none, lapsing at its holder's death or its sale, or standing;
    - charges: the fee at an outlet ([M10](#m10-flow-good)); a yearly fee from establishment kinds that draw heavily ([M42](#m42-levy)); upkeep laid on users by a key ([M55](#m55-work));
    - whether it can be cut at its head, by command, scenario or hazard.
- Transfers: water, from the production account at the source to each outlet, which is [M10](#m10-flow-good)'s first transfer with its quantity set here. Water to land is counted as delivered and used that day.
- Kept because: it decides which districts and fields go short, a builder lays it out, and cutting a canal at its head is an experiment one sketch asks for.
- Sketches: all eight.

#### M57 Ground field

The design keeps quantities that vary over the ground as grids. A ruleset declares for each its sources, what lessens it and what reads it. Four fields serve the sketches: contamination, crowding, fire risk and endemic harm.

- Type: a field declared by the ruleset. Inside the plane it is the design's grid. A rural unit carries one value for each field.
- Parameters:
    - sources and their strength: building types and establishment kinds (a cesspit, a cemetery, a tannery, a slaughter yard); waste a household holds beyond a stated quantity ([M13](#m13-recipe)'s per-head recipe); an unpaved or undrained street; a slow canal; standing water, or a land kind such as marsh that breeds fever or waste that harbours wolves; for crowding, persons to the floor area of dwellings; for fire risk, roof and wall materials, establishments that keep fires, and the season;
    - reach: the distance over which a source acts;
    - mitigation: a drain, sewer or pavement in condition; posts filled for cleaning streets and emptying pits; waste sold or carried away; compliance with a distance rule ([M54](#m54-building-rule));
    - what reads it: the quality of water drawn at a facility, and through it the households assigned there ([M61](#m61-disease)); death rates at a dwelling ([M60](#m60-vital-rates)); ignition and spread ([M58](#m58-hazard)); losses of livestock;
    - the schedule of recomputation, where it differs from the design's.
- Transfers: none.
- Kept because: fouling a well is one of the design's experiments, and exposure is what makes one district deadlier than another.
- Sketches: all eight.

#### M58 Hazard

A kind of event that starts at a rate, strikes or spreads over an extent, destroys, is met by a response and may leave someone liable. Fire is the design's: a local event resolved in hourly steps against the response a district can muster. Flood and the failure of a work are resolved at once for the tract they strike.

- Type: a kind of hazard declared by the ruleset.
- Parameters:
    - start: for fire, a yearly rate for a building, by type, season and the fire-risk field; for flood, a yearly chance for a tract, rising as the work that protects it loses condition; for the failure of a work, its condition reaching the failure level; and dates a scenario gives;
    - spread, for fire: the hourly chance of passing to an adjoining building, by its roof and wall, the width of the gap or street, and the season's wind;
    - response: who turns out and after how long, from a fire service, which is an institutional household with posts in the district, brigades owed as a duty ([M33](#m33-labour-obligation)), and householders with the equipment the building rule requires; water at outlets within reach; the method, water or pulling down the buildings in the fire's path; and the fall in spread for each responder-hour. Responders' hours are those of posts and duties already allotted to a fire service or a watch. Householders who turn out take their hours from that day's hours, idle hours first and then hours assigned to the household's own work, which are lost. No one responds with more hours than the day has left. Water is what the day's capacity of the outlets within reach has left. Each fire debits the responder-hours and water it uses, so a second fire on the same day finds only what the first left. The order of a day's passes puts the hazard pass before the passes that would use those hours and that water;
    - damage: buildings burnt or pulled down become ruins; stocks in them are lost, except in a fireproof store; occupants die at a rate; households are displaced ([M62](#m62-movement-of-persons-and-households)). For a flood: the standing crop is lost, which [M15](#m15-harvest-variation) reads; land goes out of use for a number of years or for good, or has its condition restored ([M14](#m14-land-use)); legs close; and a share of the unit's households is displaced;
    - liability: none; or the keeper of the stretch that failed owes the value of the crops and goods destroyed to those who lost them, as a row of the ledger with [M49](#m49-security-and-default)'s remedies;
    - aftermath: a switch that a trigger ([M3](#m3-switch)) sets on the share of buildings or land destroyed, under which a ruleset places a distribution, loans and grants to rebuild, remission, ceilings on wages and prices, and a replanning ([M54](#m54-building-rule)).
- Transfers: lost stocks, to the spoilage account; damages, from the liable party to those harmed; responders' hours, from their households or posts to the response; water drawn, from the outlets' day's capacity to the response.
- Kept because: the design names fire and its benchmark includes one, a run reports buildings, land and lives lost, and the failure of a dyke is what sends a countryside to the town.
- Sketches: all eight, France and the outside ruleset for fire alone.

#### M59 Campaign

An event in which an actor calls armed people away from a settlement for a term. The obligation to go is a labour obligation with armed service as its use ([M33](#m33-labour-obligation)), hired soldiers serve under a term of hire, and standing units are institutional households. A campaign is what the service consists of: absence, supply, deaths and what comes back.

- Type: a rule on an actor, which may be seated outside. Events come by scenario date, by a yearly chance in a season, or by command.
- Parameters:
    - who goes: a share of those who owe service, by labour group and status; hired companies; units; and the capital with them, which is horses, carts, ships with their crews, and porters to each hundred men;
    - the season, as a mark, and the term in days;
    - supply: a ration a day from the household's own stock, from the creditor's stores, from pay after a customary term, or from towns on the road ([M43](#m43-compulsory-purchase-and-sale) at no price);
    - losses: deaths in a campaign; the chance of a defeat and its multiplier; the share captured;
    - returns, each scaled by the outcome: captives for each hundred men, who enter as persons from the outside world under a bond where they are kept to work ([M26](#m26-bond)), and are not brought in where they are not; plunder in goods or money, to the actor and to those who served; a remittance from the outside world begun or raised ([M45](#m45-remittance)); status transitions for a share of those who served ([M25](#m25-status)), and grants of land ([M40](#m40-transfer-of-a-holding)).
- Transfers: persons and capital goods, out through the outside world and back; rations, from stock to the consumption account; pay; returns, from the outside world's account to the actor and to households.
- Kept because: it takes a tenth to a quarter of the men each dry season in one sketch and keeps servicemen from their fields for months in another, a run reports its deaths, captives and changes of rank, and its timing against the farm year decides what it costs in crop tasks and wages.
- Sketches: France (forty days from a fief; a port's ships for fifteen days); England (companies under contract at 6 and 12 pence a day; ships arrested with their crews); Babylon (servicemen away for months after the harvest, fed from the king's stores); Aztec (20 to 60 days in the dry season, a porter to every two warriors). The others' armies are institutional households, or money paid in place of service.

### Population

#### M60 Vital rates

Births, marriages and deaths. The design tracks each person's age, sex and health, runs births and household formation monthly, and files each death under its day. The ruleset supplies the schedules and what shifts them. A rural unit applies the same schedules to its rows of people by age band.

- Type: one set of schedules per ruleset, with values by weather region, status and class.
- Parameters:
    - mortality: death rates by age and sex, as a level of a model life table or a table of the ruleset's own;
    - multipliers on it: by month and region; by hunger and cold, from the shortfalls [M29](#m29-household-consumption) records over a trailing period; by the ground fields at a household's dwelling and water; by status; and a residual by kind of settlement, which is one by default;
    - childbirth: deaths of mothers for each birth;
    - care: the reduction in deaths from a stated cause for a household that obtains a named flow good ([M10](#m10-flow-good)), as a midwife's attendance, nursing in a hospital or inoculation against smallpox may give. It is nothing by default;
    - fertility: births to a married woman by age; a factor by status; and a limit, by which households below a rung of their ladder raise no more than a stated number of children, with a weight by sex;
    - marriage: age at first marriage by sex, class and region; the share who never marry, by class and by whether heir; whether years in service come first ([M32](#m32-labour-budget));
    - household formation: whether a couple founds a household, joins the husband's parents until the property is divided, or stays only if heir ([M41](#m41-succession)).
- Transfers: none. A death starts [M41](#m41-succession).
- Kept because: mortality is one of the design's reference ranges, and whether a town replaces itself decides how many people it must draw from its region.
- Sketches: all eight.

#### M61 Disease

A named cause of sickness and death beyond the schedule: endemic, tied to diet, or epidemic. An epidemic has a way in, a course, and measures an actor may take against it.

- Type: a disease declared by the ruleset.
- Parameters:
    - endemic: a hazard read from a ground field or a water source, by season;
    - diet-linked: a hazard that rises with the share of a named good in a household's consumption and, optionally, with that crop's harvest factor or with a weather event that marked its harvest ([M15](#m15-harvest-variation));
    - an epidemic's way in: a yearly chance; a gateway, with a chance for each unit of persons and goods arriving from an outside place where it is running, the outside outbreaks coming by scenario date or at a mean interval; or a condition inside, such as refugees gathered at a distribution, which multiplies the chance;
    - its course: length in months and season of peak; the shares who fall sick and who die, by age; a scale by the crowding field and by kind of settlement; and immunity, by which those alive in the place at its last outbreak are spared;
    - whether care ([M60](#m60-vital-rates)) lowers its deaths at once, or only once officers sent by an overlord, such as the commissioners of a health board, have been present for a number of days;
    - removal: the share of the sick sent to a named institutional household;
    - measures, each under a switch that a trigger ([M3](#m3-switch)) sets while an outbreak runs here or behind a gateway, with its effect on entry, sickness or length and the actor that bears its cost: closing or delaying a gateway to persons and goods from the place ([M23](#m23-gateway-and-outside-market)); sealing the settlement and suspending its markets; taking a building for the term as a house for the sick, with or without rent to its holder; stopping movement between districts; the flight of named classes ([M62](#m62-movement-of-persons-and-households)); and officers or troops sent by an overlord, as a health board's commissioners or a cordon of soldiers were, who arrive after their travel time as an institutional household ([M34](#m34-institutional-household)) and shorten the outbreak.
- Transfers: none of its own. The rent of a building taken and the cost of each measure are charges of the funds named.
- Kept because: an epidemic is in the design's benchmark, it is the main check on a town's numbers in one sketch, and quarantine is a decision with a cost in trade.
- Sketches: all eight, Aztec by a scenario date after its period.

#### M62 Movement of persons and households

The rules by which persons and households come to a settlement, move house within it, leave it and return. The design draws migrants from the rural units and lets a household in deficit leave. The ruleset declares each kind of movement, who may make it and what becomes of the mover.

- Type: rules declared by the ruleset, one for each kind of movement.
- Parameters, by kind:
    - pull: each month, from each rural unit, a base rate scaled by the gap between the town's day wage and the unit's income a head, by open places on a distribution ([M46](#m46-distribution)), by the unit's shortage of land or food, and inversely by the time of its route. It is bounded by the unit's people of statuses free to leave, with a share of the unfree who go regardless. Also the mix of single young people, who take posts with keep and go home to marry at a rate, and whole households; and, for a settlement with a gateway of a stated kind, a rate from the outside world, fixed or for each thousand residents;
    - arrival: a household that finds no dwelling or post in a number of days joins the class defined by lacking them, is turned away, or is sent home, by shares;
    - moving house. It is resolved for a whole settlement on one day of the monthly pass, before private building ([M65](#m65-private-building)), and runs in an assessment too:
        - a home suits a household when no step of dwelling that its ladder reaches with its money ([M28](#m28-ladder-of-wants)) has a higher rent ([M42](#m42-levy)) and, if the home is a whole building with a band, that band is the household's or a richer one ([M27](#m27-class)). It must also be large enough to hold all of the household's people, by its floor area ([the ruleset](ruleset.md#dwelling-shares)). Where none of the settlement's dwellings of a step holds them all, one that holds the most of them counts as large enough. For a household with a home, every dwelling of the step is compared, empty or not, so it waits for a larger one. For a household without a home, only the empty ones are, so it takes the largest of those, even if an occupied one would hold it. A home that becomes too small by this rule no longer suits its household, but nobody is put out of it. Homes are compared by a year's rent, whoever owns them, so that a home can be judged after its household's class changes. A whole building that its household owns is compared only with steps that are whole buildings too, so that an owner does not leave a house of its own for a dearer rented floor. A home let by the night suits only a household that reaches no other step. A step held only by grant or with an office is not sought, and a home of that kind always suits;
        - a step other than the present home's counts as reached only after the household's money has reached it for a stated number of months, so that one good month moves nobody. For a household without a home, a step counts as soon as its money reaches it;
        - who looks: every household without a home, and a stated share each month of those whose home does not suit them, once a stated number of months have passed since they last moved, or at any time for one that has not moved since the run began. A household once drawn goes on looking until it is suited. Only the households of classes that seek dwellings look, and not one housed with an office or an institutional household;
        - one that runs an establishment in its home counts only the steps whose share of a building may house the establishment ([M55](#m55-work)), and the establishment moves with it;
        - where: an empty dwelling of the kind that suits it, large enough for it, in its own band first and then a richer one, to rent, or to buy if its owner sells and the household has the price at its ladder's rung for a house. Districts where its class tends to live ([the ruleset](ruleset.md#people-priors)) come first, then the rest, by travel time from its work;
        - a household with a home leaves it only for one that suits it, or for one it builds ([M65](#m65-private-building)). It moves to a lesser home only at that step of its recourse ([M50](#m50-recourse)). So a household that grows poorer stays where it is for as long as it can pay;
        - a household without a home takes a dwelling that it can pay for and that is large enough for it, in this order: the kind that suits it; the same step in a poorer band; then the next step down;
        - claims are gathered and resolved together, as the design resolves competing claims. First refusal of a home for sale ([M40](#m40-transfer-of-a-holding)) comes first, then households without a home, then the rest. A household that loses a claim takes its next choice on the same day. A home left empty is open to claims the next month. Claims on lots and buildings under [M65](#m65-private-building) are resolved the same way;
        - the home it leaves: a lease is given up on the tenure's terms ([M38](#m38-tenure)). A home of its own is offered for sale, and let until it sells;
    - leaving in deficit, the last step of [M50](#m50-recourse): where the household goes, what it carries, and the share that returns within a number of years once the cause has passed;
    - refugees: when a rural unit's assessed harvest falls below a threshold or a flood strikes it, the share of its households that goes to the nearest settlement with a distribution open, and the shares that afterwards go home, settle, are enlisted ([M34](#m34-institutional-household)) or die;
    - flight from an outbreak ([M61](#m61-disease)): the classes, the share and the term;
    - displacement, by a hazard, a demolition or an eviction: the household seeks a dwelling as its class does, and failing that takes the arrival rule;
    - between rural units: a household that leaves a unit, or forms in one with no land to take, goes to a unit within a stated distance that has holdings open to takers ([M38](#m38-tenure)), weighted by the due asked;
    - attached movement: households tied to an actor, an office or an institutional household arrive and leave with it, as when a garrison is posted, an official comes from outside for a term ([M36](#m36-office)) or a ruling actor is removed;
    - directed movement: a foundation's quota ([M53](#m53-foundation)), captives ([M59](#m59-campaign)), or a dated movement the scenario gives.
- Transfers: persons and households, between the rows of rural units, the settlement and the outside world, with the money and goods they carry. What crosses to the outside world goes to its account. A household that moves house keeps its money and goods, and pays for the home it buys as [M40](#m40-transfer-of-a-holding) gives.
- Kept because: it decides who can live where, it is how a household's wealth shows in where it lives, a town whose deaths exceed its births exists only by it, and flight is the form a famine takes in three sketches.
- Sketches: all eight.

### Generation and findings

#### M63 Prior

A distribution that says what a place of a kind usually looks like. The generator draws from it, and the plausibility tier of validation reports a drawn city that falls outside it.

- Type: a table declared by the ruleset, keyed by kind of settlement ([M52](#m52-standing)) and by location: street rank, frontage, distance to a market or the centre, inside or outside the wall, and a quarter by status where a foundation template has them.
- Parameters, each a range or a distribution:
    - the plan: people to the hectare; the shares of land by use and by status of holder; block size; plot frontage and depth; street width by rank; building types with their storeys and materials; households to a building;
    - for each thousand residents: establishments by kind and size; facilities (a well to 200 to 400 people, a patrol post every 470 m); institutional households and their size; corporate actors;
    - the people: the shares of statuses and classes, the shares of occupations among the heads of each class's households, household size, and tenures, which [M25](#m25-status), [M27](#m27-class), [M30](#m30-occupation-and-posts) and [M38](#m38-tenure) declare and this table holds;
    - the country: people to the square kilometre, households to a village, land to a household by land kind, the shape of a field, animals to a household.
- Transfers: none.
- Kept because: generation is a builder's command, and a finding is a report.
- Sketches: all eight.

#### M64 Threshold and reference range

A threshold turns a metric of a run into a finding. A reference range states what a metric should be for a named reference city or region, and the tests of a ruleset assert it. The balance tier computes its bounds from figures the mechanisms already hold.

- Type: thresholds and ranges declared by the ruleset, attached to metrics the simulation publishes.
- Parameters: the metric; the bounds; the severity; the years over which it is measured; and, for a reference range, the city or region and the source.
- The metrics are those the mechanisms report, among them: consumption a head and the staple's share of a wage; prices against their reference; stocks in days of supply; dependence on outside trade and the fiscal balance; arrears, and households at each step of recourse; the share of land by class of holder; density; deaths by age and cause, life expectancy, and the town's excess of deaths over the country's; natural increase and net migration; water delivered a head; exposure to each ground field; buildings burnt in a year; works impaired, failed and unfinished.
- The balances include: people against the capacity of their outlets; a region's irrigated area against its sources; each keeper's revenue against the upkeep of its works and the support of its institutional households; labour owed against the labour its works need; a hinterland's surplus and carriage against a city's demand.
- Transfers: none.
- Kept because: findings are what a run and an assessment report.
- Sketches: all eight.

## Folded

Each of these is named by a sketch as something to express and is a parameter, an instance or a result of the kept mechanisms shown. A sketch named in brackets is the one that raises it.

### Time and money

- The calendar mark as a mechanism of its own: marks are declared on the calendar ([M1](#m1-calendar)).
- The trigger as a mechanism of its own: a rule of an actor that changes a switch ([M3](#m3-switch)).
- Market interval, market days and fairs: a date expression giving a market's days ([M1](#m1-calendar), [M17](#m17-market)), with the offset between neighbouring towns as a slot. A fair is a market whose days are a yearly range.
- Festival days: a mark, a stoppage ([M2](#m2-working-time)) and, for public spending, an occasion of [M37](#m37-fund) or [M46](#m46-distribution).
- Payment terms and quarter days: date expressions held by each rent, wage and levy, with shared terms declared once as marks.
- Fast days: a mark and the forbidden members of a need ([M11](#m11-need)).
- Eves and short days: the hours cut in [M2](#m2-working-time). Movable feasts: anchors of [M1](#m1-calendar).
- The farm year: season marks used by crops ([M13](#m13-recipe)), with regional farm years as switches ([M3](#m3-switch)). The hunger gap is a result.
- Seasons of sailing, of a canal and of a fair cycle, gateway seasons, and the dry season of war and works: season marks that [M22](#m22-route-leg), [M23](#m23-gateway-and-outside-market), [M33](#m33-labour-obligation) and [M59](#m59-campaign) refer to.
- Law terms, parliaments, examination years and a triennial sacrifice: marks that [M34](#m34-institutional-household)'s presence and the occasions of [M42](#m42-levy)'s levy terms refer to.
- Work stoppage and day length as separate mechanisms, working hours, night work, and trade at night (Song): [M2](#m2-working-time).
- Regional forms of a ruleset: switches set at the start ([M3](#m3-switch)).
- The short string and the trades' own counts (Song), and a second money at a fixed rate (France; Tokugawa's gold and copper as the sketch fixes them): named units of [M4](#m4-money-of-account).
- A second money at a moving rate (Tokugawa; Song's iron coin): a reckoning unit with a dated rate ([M8](#m8-rate-table)).
- Goods that pass in payment at a par or official value (Aztec capes; Song silk and silver; Babylon barley): entries in a rate table, used through [M7](#m7-obligation).
- Notes issued by an actor (Song; Tokugawa): a loan that cannot be refused, with no term, and a claim on its issuer ([M48](#m48-loan), [M7](#m7-obligation)). They are not money, and their fall in value when over-issued is the discount on a claim. Merchants' bills and transfers on a money-changer's books need nothing, since money of account is already balances.
- Barter, and a retailer who must accept the staple (Babylon): settlement in a good ([M7](#m7-obligation), [M8](#m8-rate-table), [M17](#m17-market)).

### Goods and production

- Crop as a mechanism of its own: the field form of a recipe ([M13](#m13-recipe)).
- Land condition as a mechanism of its own: the condition of a land kind ([M14](#m14-land-use)).
- Hire of an ox, a plough team or a pack animal (Babylon): [M13](#m13-recipe)'s hire of capital.
- Grade or quality of a good: separate goods where it matters, and otherwise a par within a range ([M9](#m9-good), [M8](#m8-rate-table)).
- Period measures, and bread sold as loaves of fixed price and varying weight: display measures of [M9](#m9-good). Bread is stored by weight.
- Containers: inputs of the recipes that fill them ([M13](#m13-recipe)).
- Household processing labour (Aztec) and the hours of provisioning outside the market (Babylon): the household venue of [M13](#m13-recipe), with [M32](#m32-labour-budget).
- Waste as a good (night soil; urine): a good with a per-head household recipe ([M13](#m13-recipe)).
- Livestock, herds, flocks, wool, dairy, slaughter and droving: goods by head with a fodder need and a capital role ([M9](#m9-good)), the herd form of [M13](#m13-recipe), and a mode in which the goods carry themselves ([M21](#m21-carriage-mode)).
- Boats and ships as carrying capacity: a good in tonnes of burden with a capital role ([M9](#m9-good)).
- Services, baths, water-carriers and water sold by the boatload: flow goods ([M10](#m10-flow-good)), a bath being made with fuel ([M13](#m13-recipe)). A cistern: [M10](#m10-flow-good)'s stock at a facility or dwelling.
- A mine whose ore is not a good, fisheries, lake foods and salt pans: extraction sites ([M13](#m13-recipe)).
- Restriction on a good and trading privilege as separate mechanisms: one rule with the act as a parameter ([M12](#m12-restriction)).
- Legal caps on dress, goods and houses: [M12](#m12-restriction), with [M27](#m27-class)'s dwellings and [M54](#m54-building-rule)'s forms.
- Freemen's retail monopoly, the staple, river merchants, a castle town's monopoly, wholesalers' bodies, and regrating: [M12](#m12-restriction).
- Rotation, fallow, double cropping and several crops a year: courses of [M14](#m14-land-use).
- Cash crops on land taxed as though it grew the staple (Tokugawa): the responsive plan of [M14](#m14-land-use).
- Vines, orchards and palms as capital: a land kind reached by a conversion with years to bearing ([M14](#m14-land-use)), and a tree crop ([M13](#m13-recipe)).
- Reclamation, new fields, land made from water and enclosure: conversions of [M14](#m14-land-use), the last open to a holder with a stated share of the unit and ending [M16](#m16-common-right). Throwing holdings together is purchase ([M40](#m40-transfer-of-a-holding)).
- Bought fertiliser, night soil, lake mud and green manure from common grass: inputs with a response ([M13](#m13-recipe)).
- The water a crop needs: [M13](#m13-recipe), served by [M56](#m56-water-network).
- A source that runs low in a dry year, so that the tail of a canal goes short first (Babylon, Tokugawa): [M15](#m15-harvest-variation)'s yearly factor on [M56](#m56-water-network)'s sources. A work or a reclamation that takes another place's water or raises its flood chance (Song, Aztec): [M55](#m55-work)'s harm, and [M14](#m14-land-use)'s conversions.
- Flood at harvest, frost, insects, a failed canal, runs of bad years, and loss assessed by inspection: events and persistence of [M15](#m15-harvest-variation), with floods and failed works drawn by [M58](#m58-hazard). The assessed loss is a result.
- Tribute fields worked for a ruler, and a levy as cultivation of designated land (Aztec): a crop ([M13](#m13-recipe)) on land the recipient holds, with labour owed ([M33](#m33-labour-obligation)).
- Land that harms what is near it, such as marsh that breeds fever: a land kind ([M14](#m14-land-use)) that is a source of the endemic field ([M57](#m57-ground-field)).

### Consumption and classes

- Provisioning outside the market (Babylon), the share of households that buy bread (Rome), and the share of its staple a class does not buy: the order of sources and the form of the staple in [M29](#m29-household-consumption). The shares are results.
- Rations larger than one person eats: the surplus feeds dependants ([M29](#m29-household-consumption)) or is sold ([M19](#m19-stockholding-rule)).
- Heavier eating at heavy work: the ration of a term of hire or of a duty that feeds the worker ([M31](#m31-term-of-hire), [M33](#m33-labour-obligation)). Otherwise a class's ladder stands for its average, and the difference by the day's work is left out. A porter's food on the road is inside the tariff ([M21](#m21-carriage-mode)).
- Cooked food bought in place of grain and fuel (Song, Aztec): members of a need ([M11](#m11-need)) and the fallback of [M29](#m29-household-consumption).
- The ruler in three parts: an actor with a fund ([M35](#m35-corporate-actor), [M37](#m37-fund)), a family household at the top grade ([M27](#m27-class)) and a court ([M34](#m34-institutional-household)).
- A village's own ladder: classes with shares by kind of settlement ([M27](#m27-class)). Servants and slaves listed as classes, and a great merchant house with living-in staff: resident dependants of an ordinary household.
- Lending, land and rent charges as wants (Babylon); spending obliged by rank (Tokugawa); arms kept by wealth and attendants owed by assessment; offerings, alms, masses and foundations from the giver's side; ceremonial consumption and cyclical renewal (Aztec): rungs of [M28](#m28-ladder-of-wants).
- Counts of occupations, sizes of establishments, shares of statuses and classes, and household sizes: priors ([M63](#m63-prior)).

### Markets, stocks and carriage

- Night markets, specialised and appointed markets, and compulsory attendance: parameters of [M17](#m17-market). Forestalling: its sale-only rule. Engrossing: [M19](#m19-stockholding-rule)'s forced release.
- The marketplace as a monopoly facility (Aztec): [M17](#m17-market) with the sale-only rule, and a levy ([M42](#m42-levy)) on what is brought.
- The assize of bread and ale, and a shop price that follows the wholesale price: [M18](#m18-price-rule)'s derived rule. An assize that works as a licence fee (England): a direct levy ([M42](#m42-levy)).
- Wholesalers, brokers and retailers in tiers (Song, Tokugawa): one tier of stockholders ([M19](#m19-stockholding-rule)), with a body's commission as [M12](#m12-restriction)'s fee.
- Starting prices, and a price set as the nearest surplus region's plus carriage: reference prices ([M18](#m18-price-rule)) and outside prices ([M23](#m23-gateway-and-outside-market)). The seasonal swing and the multiples reached in dearth are results.
- Price intervention (Rome, Tokugawa): [M18](#m18-price-rule)'s bounds and [M19](#m19-stockholding-rule)'s public prices, under a trigger ([M3](#m3-switch)).
- Public stockholding: the public parameters of [M19](#m19-stockholding-rule). A public stock lent out (Song), village granaries that lend (Tokugawa) and barley let go as loans (Babylon): its loan channel, with [M48](#m48-loan).
- Grain kept unthreshed and rice in the husk: the crop's output good, with its own rate in [M20](#m20-store).
- Warehouses with a capacity, owner and rent (Rome), and a storage fee (Babylon): [M20](#m20-store).
- The warehouse receipt (Tokugawa): ownership of stock in another's store ([M20](#m20-store)) and, for a bill issued ahead of the rice, an obligation to deliver ([M7](#m7-obligation)). Lending on a voucher or a warehouse bill: a security of [M49](#m49-security-and-default).
- Income in a good that must be sold (Tokugawa): [M7](#m7-obligation), [M19](#m19-stockholding-rule) and [M48](#m48-loan).
- The carriage tariff, carriage restriction, and loss and theft on the way: [M21](#m21-carriage-mode).
- Ports, transhipment and a bridge that divides a port: handling points of [M22](#m22-route-leg).
- Through traffic at a town on a trunk route (Song): [M23](#m23-gateway-and-outside-market).
- The post-station relay (Tokugawa): handling at each station ([M21](#m21-carriage-mode)), a privilege on the stretch ([M12](#m12-restriction)) and a duty of [M33](#m33-labour-obligation) at [M21](#m21-carriage-mode)'s official fare.
- The canal relay and a state's own fleet (Song): depots and a carrier of [M24](#m24-consignment). The removal of the relay is a switch.
- A village's duty to carry its tax to the landing (Tokugawa): [M7](#m7-obligation)'s place of delivery with a distance limit.
- A lower river rate on broad, slow rivers: a leg's multiplier on the tariff ([M22](#m22-route-leg)).
- Carriage by person (Aztec): a mode without capital ([M21](#m21-carriage-mode)) on a leg whose capacity is labour ([M22](#m22-route-leg)).
- Waterways in the settlement (Babylon, Aztec): water segments ([M22](#m22-route-leg)) and quays as gateways ([M23](#m23-gateway-and-outside-market)).
- A gateway opened or closed by price (England), an export ban, and a cap on foreign trade with a named body of buyers (Tokugawa): [M23](#m23-gateway-and-outside-market) and [M12](#m12-restriction), under a trigger ([M3](#m3-switch)).
- Sale of a levy in a distant market (Tokugawa): [M24](#m24-consignment) to an outside market.
- Tax grain and tribute from beyond the map (Rome; Aztec), payments to another state, plunder, and gifts from other rulers: [M45](#m45-remittance) with the outside world.
- State trade (Song): [M19](#m19-stockholding-rule)'s purchases with [M48](#m48-loan)'s sale on credit.
- Dearth response: a trigger of [M3](#m3-switch) and the measures it switches. A cut in brewing in a short year (Tokugawa): a cut of [M13](#m13-recipe) on rice in every brewing recipe together, under a trigger.

### Persons and work

- Status transition as a mechanism of its own: the transitions of [M25](#m25-status).
- Status earned by building a ship or a house (Rome), rank given for grain in a famine (Song), and a noble who loses the status by trading (France): prompts and payments of [M25](#m25-status)'s transitions. Leprosy: a transition at a yearly rate whose consequence is entry to an institutional household ([M34](#m34-institutional-household)).
- A bond stood for jointly by several households (Aztec): [M26](#m26-bond), released by [M51](#m51-remission)'s act. Persons sold to buyers from outside in a famine (Aztec): [M26](#m26-bond)'s sale to the outside world.
- Order (Rome), estates and the peerage: a dimension of [M25](#m25-status), entered by a transition. A fee to join an order: the transition's payment with an actor as payee.
- A household's grade, and host and guest households (Song): bands of [M39](#m39-assessment), not statuses.
- Status assigned at birth whatever the parents' status: [M25](#m25-status)'s birth rule.
- Restriction on movement by status, districts of residence, occupations reserved to a status, land by status of holder, and the alien barred from land: flags of [M25](#m25-status), read by [M62](#m62-movement-of-persons-and-households), [M30](#m30-occupation-and-posts) and [M38](#m38-tenure).
- A scale of fees by standing (Babylon): [M10](#m10-flow-good)'s fee schedule.
- Manumission, also by will from [M41](#m41-succession)'s free part; a year and a day; ordination; denization; the examination (Song); rank by deeds (Aztec); sale of status (Song); a feast that holds a standing (Aztec): transitions of [M25](#m25-status).
- Trade in persons (Rome), pledge and debt service of a person (Babylon), redeemable bondage (Aztec) and the slave who lives apart on a fund: [M26](#m26-bond), with [M49](#m49-security-and-default).
- Service for an advance, concubines taken by contract, and the women of a licensed quarter: [M31](#m31-term-of-hire) for a term, with an advance and a status for the term.
- Wage ceiling, a ruler's tariff of hires (Babylon), and wages by hour and season, with and without food: pay parameters of [M31](#m31-term-of-hire).
- Compulsory service, labour withheld (England), service as a stage of life, and work divided by sex: [M32](#m32-labour-budget).
- Retaining fee, the stipend and retinues: [M31](#m31-term-of-hire)'s retained period, with a cap among [M27](#m27-class)'s dependants, and [M38](#m38-tenure) where the stipend is hereditary. A lord's withholding of stipends: pay paid short.
- Pay in several goods (Song), rations, and a table kept for those who hold a post: [M31](#m31-term-of-hire) through [M7](#m7-obligation).
- Putting out (England, Tokugawa) and the state's advance against silk (Song): posts worked by the piece in the worker's home ([M30](#m30-occupation-and-posts), [M31](#m31-term-of-hire)), which a rural unit's members take from its labour budget.
- Fibre issued and cloth returned as tribute (Aztec): a levy in kind ([M42](#m42-levy)) made by a household recipe, with materials given out under [M46](#m46-distribution).
- A benefice, a living, a field held for service, an office share, a share of profits or offerings, and the excess over a quota: [M31](#m31-term-of-hire)'s attached income, on a holding of [M38](#m38-tenure).
- Work that repays a loan (Babylon): a row of [M33](#m33-labour-obligation) created by [M48](#m48-loan).
- Apprenticeship: a term of [M31](#m31-term-of-hire) with a premium, limited by a body ([M35](#m35-corporate-actor)). A gang hired by the task: hire by the job.
- A licence tag for day labourers (Tokugawa): dues to an actor ([M42](#m42-levy)).
- Office by draft or by hire (Song), keeping an animal for an actor (Song), and every named labour due (a town's days, a patron's days, the corvée, canal upkeep, village and ward labour, assisting villages, the rota of public works, watch and ward, castle guard, militia drill, fire duty, the manning of a wall): [M33](#m33-labour-obligation).
- Military levy: [M33](#m33-labour-obligation) for the obligation and [M59](#m59-campaign) for the campaign, with host service and the serviceman's field as [M38](#m38-tenure) held for it. The general summons is the extraordinary call, a town's contingent the community base, and ships and carts the capital goods.
- Commutation, scutage and a duty of service replaced by a yearly payment: [M33](#m33-labour-obligation)'s commutation, [M45](#m45-remittance) or [M42](#m42-levy). Service money (Song): a direct levy ([M42](#m42-levy)) by band under a switch, paid to a fund whose first charge is the wages of the posts.
- Hospital, almshouse, college, court, camp, cloister, gaol and relief shelter; young people taken into a house or school for a term (Aztec); a labour force the keeper assigns (Song); gangs owed by places off the map (Aztec); captives kept to work (Babylon); fire services and patrol posts; garrisons and soldiers' families in camps: [M34](#m34-institutional-household). A corrody: its admission for a fee.
- Recruitment (Rome; Song): [M34](#m34-institutional-household)'s admission. Discharge settlement (Rome): its exit, with a bounty or a grant ([M40](#m40-transfer-of-a-holding)), and a source of settlers in [M53](#m53-foundation).
- Itinerant household and gathering as a mechanism of its own; visits, parliaments, pilgrims, allies quartered on a host, an army passing; and a standing establishment in another city (Tokugawa): [M34](#m34-institutional-household)'s presence, lodging and funding, with [M45](#m45-remittance).
- Requisition and billeting: carriage, animals and crews, [M33](#m33-labour-obligation); food and fodder, [M43](#m43-compulsory-purchase-and-sale) at no price; lodging, [M34](#m34-institutional-household)'s hosts. A standing right of hospitality at religious houses is the same duty.

### Corporate actors and holdings

- Body of members, association and body of holders as mechanisms of their own; craft guild, company, trade association, college of a profession and fraternity; licensed quantity held as a share (Tokugawa); mutual-responsibility group and groups of five (Song); corporate tenure with reallocation (Aztec); community of holders and periodic redistribution (Tokugawa): a body of [M35](#m35-corporate-actor), with [M38](#m38-tenure)'s forfeiture and regrant.
- The state's treasuries, a town's chest, revenue assigned to an expense, and the endowed trust: [M37](#m37-fund). Land attached to a function (Aztec): a restricted fund whose revenue is a holding that cannot be sold.
- Elections, entry fees for office, obligatory spending by officers and liturgies (Rome): [M36](#m36-office), with [M42](#m42-levy).
- Jurisdictional patchwork, precincts, and two lords who share one place: [M35](#m35-corporate-actor)'s jurisdiction and partners, and joint superiors in [M38](#m38-tenure).
- Villages that are no corporate actor (Rome; Song): rural units or settlements with no actor of their own, run by another's offices ([M35](#m35-corporate-actor)).
- The seigneurie, the manor and the estate: a superior with land in hand ([M38](#m38-tenure)), dues and levies ([M42](#m42-levy)), its mill, oven, court and tolls being levies of the same actor. The demesne is land in hand, worked by service, by hire or by a lessee.
- Tenure chain, sub-letting and head lessees: holdings held of holdings ([M38](#m38-tenure)). Division of a unit's revenue up a chain of holders: [M42](#m42-levy)'s share of net receipts on each link.
- Lease and share tenancy, rural letting, the lease with stock, the lease to plant and the lease to reclaim: a term, supplied capital and an end-of-term share in [M38](#m38-tenure), with a due and its years of exemption ([M42](#m42-levy)).
- Quota contract (Babylon): a holding with the superior's capital and a fixed due in kind. The excess is the holder's and the shortfall is arrears. A palace's goods passed to merchants to sell: [M43](#m43-compulsory-purchase-and-sale).
- Share of harvest in kind and fixed due on a parcel, as rent or as tax, and rents by kind of dwelling, by the night and by the day: forms of [M42](#m42-levy).
- Service holding (Babylon), the fief, military tenure, customary tenure with labour services, and lots held for a relay duty: [M38](#m38-tenure) held for a service of [M33](#m33-labour-obligation).
- Office share (Babylon), office held as a heritable tenure, a stipend held as a fief, a house lot granted with a post, and fields that go with an office: [M38](#m38-tenure) with an office as its object or its condition.
- Vacant property decree (Rome), reallotment after disuse, loss by absence, a tax holiday for taking vacant land, and lowering a due to fill a vacant holding (England): forfeiture and regrant in [M38](#m38-tenure), with [M42](#m42-levy)'s exemption.
- First refusal (Song), a body's consent (Tokugawa), and sale forbidden or confined to a status: conditions of [M40](#m40-transfer-of-a-holding) and flags of [M38](#m38-tenure).
- Allotment by rank, land given on discharge or for deeds, a reclaimer's title to new fields, and made land becoming its maker's: grants of [M40](#m40-transfer-of-a-holding).
- A lord who holds by revocable grant, and the removable ruler (Tokugawa): an actor's holding at its overlord's will ([M38](#m38-tenure)), and the loss of a standing with attached movement ([M52](#m52-standing), [M62](#m62-movement-of-persons-and-households)).
- Who repairs a house, and who pays the tax on let land: parameters of [M38](#m38-tenure). An absentee's agent: [M42](#m42-levy)'s cost of collection. The shares of owner-occupiers, landlords and institutions in a town: priors of [M38](#m38-tenure).
- Census and registers of persons and land (Rome; Babylon; Song): [M39](#m39-assessment)'s survey, with a body's register. A registered count is the count at the last survey.
- Bequest rule, division of a building among heirs (Babylon), dowry and bride-price, adoption, the one-heir rule, the floor on partition, division of a household before death (Song), wardship, a lord's claim on a serf's goods, a former master's share of a freed person's estate, and land of an extinct household passing to the state: [M41](#m41-succession).

### Levies and transfers

- Due on a holding, direct levy, apportioned levy and levy on an event as mechanisms of their own: the four bases of [M42](#m42-levy).
- Charge on a change of holder as a mechanism of its own; levy on succession (Rome); the licence for a corporate buyer, entry fines, heriot, relief, fees on sale and a tax on the deed: events of holdings in [M42](#m42-levy).
- Per-load toll, sales tax, customs duty, market dues, excises, transit tax, weighing and stall fees, a duty on each cloth or block of metal, and a levy on a facility's by-product: events of goods in [M42](#m42-levy).
- Monopoly facility with a fee in kind: [M42](#m42-levy)'s facility event with its binding rule, on [M13](#m13-recipe)'s custom recipe.
- Incidents of status: a head tax, a lord's tax at will and a marriage fine, [M42](#m42-levy); escheat, [M41](#m41-succession).
- Fines of courts and of street offences, licences and payments by crafts, and a body's dues and fines: [M42](#m42-levy).
- Feudal aids, taxes on movables and extraordinary taxes: a direct or an apportioned levy ([M42](#m42-levy)) on an occasion, or as a step of [M50](#m50-recourse).
- Surcharges, delivery elsewhere and conversion (Song), remission to decayed towns and by inspected loss, and tax holidays: [M42](#m42-levy)'s levy terms.
- Farm of a revenue, concession and direct collection (Rome), and franchise (Song): collection in [M42](#m42-levy)'s levy terms. The farm is a holding ([M38](#m38-tenure)) for a fixed sum, so the farmer bears the year's risk and takes its margin.
- The fee farm held by a community for ever (England): a fixed remittance ([M45](#m45-remittance)), with the levies it replaced now paid to the town.
- A licensed broker who answers for the tax on a bargain (Song), and stewards resident in each district (Aztec): collection by officers.
- Works contract (Rome; Babylon), work norms and building recipes: [M55](#m55-work)'s build cost and hire by the job, paid from a fund.
- Grant of standing, charters, market and fair grants, communes, incorporation, grades of ward, stages of standing, kinds of settlement, a town that is no corporate actor (Song), rules of a district (Song), and the protected radius of a market: [M52](#m52-standing). An overlord's intervention in an indebted town: [M45](#m45-remittance)'s remedy.
- Compulsory purchase with the actor as seller (England; Babylon), and the army as a buyer: [M43](#m43-compulsory-purchase-and-sale).
- Claim on the state (Song): payment by a transferable row of the ledger ([M7](#m7-obligation)), in [M43](#m43-compulsory-purchase-and-sale) and [M44](#m44-monopoly-of-a-good). Issue beyond the goods behind it is a step of [M50](#m50-recourse) that ends as arrears.
- Entitlement (Rome), alms, the dole, the relief list, festival feeding, occasional transfer in money or goods, rewards for war, and an allowance to prisoners: [M46](#m46-distribution).
- Redistribution from stores (Aztec): a table for those on duty, [M31](#m31-term-of-hire); food for levied labour, [M33](#m33-labour-obligation); materials for the palace's craftsmen, inputs of its own establishments; rewards and festival food, [M46](#m46-distribution); gifts to rulers, a charge of [M37](#m37-fund); capital for trade, [M24](#m24-consignment).
- Benefaction (Rome), offering in kind, bequests for the soul and to companies, and the costs of weddings and funerals: [M47](#m47-gift-and-offering), with [M28](#m28-ladder-of-wants) and [M41](#m41-succession)'s free part. An institution whose intake is shared among its office-holders (Babylon): [M47](#m47-gift-and-offering)'s division by shares.
- A parish that brews and sells ale for its funds: an establishment the actor runs on marks.
- Unfinished and rival monuments: a result of [M55](#m55-work), paid for by [M47](#m47-gift-and-offering) and [M36](#m36-office)'s obligatory spending.

### Credit

- Rente and rent-charge: a loan with no term ([M48](#m48-loan)) whose charge is a due on a holding ([M42](#m42-levy)). An annuity: a loan for the lender's life, or a retained fee ([M31](#m31-term-of-hire)) where it is granted.
- Conditional sale (Song), the pawn of a parcel (Tokugawa), a pledge whose use stands for interest, and a distress sale with a right to buy back (Babylon): the possessory pledge of [M49](#m49-security-and-default).
- Loan at interest (Babylon), loan to households (Song), state loans, pawnshops, granaries and temple funds that lend, and lending as a want: [M48](#m48-loan). A temple's loans to the poor (Babylon): [M48](#m48-loan) with no charge and no date. Loan without remedy (Tokugawa): [M48](#m48-loan) with no step in [M49](#m49-security-and-default) but refusal.
- Distraint, and guarantee by a group (Song): [M49](#m49-security-and-default), with [M35](#m35-corporate-actor)'s groups.
- The sale of a claim at a discount: vouchers and certificates sold to dealers (Song), a warehouse bill issued ahead of the rice (Tokugawa) and bills payable at a later fair (England): [M7](#m7-obligation)'s sale of a claim, with the outside world as a party to a price left owing through a gateway ([M23](#m23-gateway-and-outside-market)). Certificates of status granted to an officer in place of funds (Song): a remittance ([M45](#m45-remittance)) paid in claims that the receiver sells.
- Mutual loan clubs (Tokugawa): loans of [M48](#m48-loan) among the households of a place, at no charge.
- Sale on credit, including a running balance at a shop: [M48](#m48-loan) with the unpaid price as principal. The scarcity of coin (England): the share paid down. Loans for trade (Babylon): a class of [M48](#m48-loan) due on a shipment's arrival.
- Agents who lend against deliveries to come (Tokugawa): [M48](#m48-loan) repaid from an assigned income.
- Recourse in deficit and a fund's deficit rule as separate lists: [M50](#m50-recourse).

### Settlements, works and population

- Decline and abandonment (Babylon): results of vacancy ([M38](#m38-tenure)), decay ([M55](#m55-work)), lapse ([M52](#m52-standing)), a failed network ([M56](#m56-water-network)) and movement ([M62](#m62-movement-of-persons-and-households)).
- Colonisation by quota (Aztec), the locator and joint founders: [M53](#m53-foundation).
- Plot change: [M65](#m65-private-building), and commands under [M54](#m54-building-rule), with decay ([M55](#m55-work)). Sale and inheritance divide rights into measured parts ([M40](#m40-transfer-of-a-holding), [M41](#m41-succession)) and change no boundary.
- Land making and works that change a tract (Aztec), made ground and the filling of a moat: a change of plot ([M54](#m54-building-rule)) or a conversion ([M14](#m14-land-use)) that needs a condition a work gives ([M55](#m55-work)).
- Building rules (Rome) and limits on building by status: [M54](#m54-building-rule). Fire as a planning constraint (Tokugawa): [M54](#m54-building-rule), [M58](#m58-hazard) and [M20](#m20-store)'s fireproof store.
- Aqueduct, conduit, channel with draw-points, irrigation network (Babylon) and water right of a rural unit (Tokugawa): [M56](#m56-water-network).
- Drains, sewers, paving, public latrines, street cleaning and the emptying of pits: works ([M55](#m55-work)) and posts that mitigate a field ([M57](#m57-ground-field)).
- Walls, gates, bridges, quays, cranes, halls, granaries, schools and temples: kinds of work ([M55](#m55-work)). A gate is a point on a segment with a capacity and [M42](#m42-levy)'s toll.
- Work with a hazard (Song): [M55](#m55-work)'s protection of a tract, with [M58](#m58-hazard). Flood with liability (Babylon): [M58](#m58-hazard)'s liability.
- Upkeep and decay of buildings (Babylon): [M55](#m55-work) with the holder as keeper.
- Seasonal and local disease (Rome): [M60](#m60-vital-rates)'s monthly multiplier and [M57](#m57-ground-field)'s endemic field. Deaths from famine and from cold: [M60](#m60-vital-rates)'s multipliers on [M29](#m29-household-consumption)'s shortfalls.
- Epidemic by gateway, quarantine and epidemic response from outside: [M61](#m61-disease), with [M3](#m3-switch).
- Tenants moving between manors, and lords competing for them (England): [M62](#m62-movement-of-persons-and-households)'s movement between rural units, drawn by [M38](#m38-tenure)'s regrant of vacant holdings. An official's household that comes and goes with a term of office (Rome, Song): [M36](#m36-office)'s appointment from outside, with [M62](#m62-movement-of-persons-and-households).
- Health service that changes mortality: [M60](#m60-vital-rates)'s care, with [M10](#m10-flow-good). Limit on children (Song): [M60](#m60-vital-rates).
- Migration pull (Rome), refugees (Song), flight and return, and service away from home: kinds of [M62](#m62-movement-of-persons-and-households).
- The reference town and the large city: fixtures for tests, with reference ranges ([M64](#m64-threshold-and-reference-range)). Whether a town has a wall, a charter or a fair is a fact of its document or scenario.

## Left out

These are named by a sketch and are in no mechanism, because a run would report nothing different and no builder or player would act on them.

### Money and measures

- Coins as objects: denominations as struck, weights and fineness, and the weighing of silver. The design excludes them.
- Debasement and recoinage (France from 1295, Song from 1103, England in 1464, Tokugawa in 1695). Each sketch models one coinage throughout, and no price responds to the quantity or content of money.
- The scarcity of coin, beyond the terms of credit in [M48](#m48-loan). Counterfeit money.
- Balances held in a second money, and the money-changer's trade in one metal against another. [M8](#m8-rate-table) keeps the effect on incomes.
- Differences in the value of money from place to place inside the map (Aztec), beyond the gateway price of the money good.
- A 260-day count with its lucky and unlucky days, year names, regnal and era dating, and canonical and seasonal hours. They are for reading sources.
- Intercalation by a ruler's order as it happened (Babylon), and the crescent as seen at a town's longitude. [M1](#m1-calendar)'s rule replaces both.
- Local variation in measures, and the inspection of false measures.
- Rates for comparing one ruleset's money with another's, which are aids to writing a ruleset.
- Money-changing and deposit banking. Money of account is already balances.

### Goods, markets and carriage

- A household's stock of water. Only a cistern stores water.
- Goods the sketches name and decline to track (cider, horse-bread, writing tablets, ink, earth for bricks, cotton in Song). A ruleset can add a good, and no mechanism is involved.
- Trading in price differences without delivery (Tokugawa). It moves no goods.
- Insurance of shippers by an actor, and loss-sharing leagues of cargo owners. They move the transit loss among owners and to the actor, in sums too small to change what a run reports.
- The age of a stock: vintages, the discount on old wine and old rice, issuing the oldest first, and spoilage that begins only after some days. A stock is one quantity with one keeping rate, which a ruleset sets to give the loss over the usual time between purchases. Quality lost in store, as distinct from weight lost.
- Judges in a market, a fixed place for each good within a market, and the search for stolen goods.
- The hosting of foreign merchants, and rules on how they spend their takings. Visiting merchants are the outside world's side of a gateway and hold no balance on the map for a rule to bind. A cap on a partner's trade is in [M23](#m23-gateway-and-outside-market).
- Different prices for one good at different markets of a city. The sketches' differences are between cities.
- Markets inside rural units, and trade between rural units or between outside places, other than the through traffic of [M23](#m23-gateway-and-outside-market). A rural unit trades with the city, and the rest is the outside world's.
- A market in persons, with its appointed markets (Aztec), and a moving price for persons. The sale of a person is an event ([M26](#m26-bond)).
- A carrier's food and a drove's pasture as separate flows. Both are in the tariff.
- The shifting of a river's course. It is a scenario event that closes a canal.
- Retail prices of single purchases. They are calibration.
- A separate price for smuggled goods. The leak is a share of demand at a factor of the price.

### Persons, work and bodies

- Rights of dress, seating and address; marks worn by a status; scales of fines for injury; lighter punishment for rank; courts of a status's own. None changes a levy, a wage or a dwelling.
- Warranties on the sale of a person, rewards for runaways, sanctuary, and the warnings required before a bonded person is sold on.
- The flight of bonded persons and tenants as such, collective petition and revolt (Tokugawa, Aztec). A household's flight in a dearth is [M62](#m62-movement-of-persons-and-households)'s.
- Persons bought or captured to be killed in rites (Aztec). They touch too few people to report, and captives not kept to work are not brought in ([M59](#m59-campaign)).
- A manager's share of an establishment's takings. An establishment run by a dependant is its owner's.
- Brokers and heads of trades who find workers, and the places where day labourers wait. Matching is the design's.
- A guild's inspection of quality, and how its wardens are chosen. Fines arrive at a rate.
- Clients who call on a patron, and traditions of work by sex that carry no rule.
- The rise of craftsmen's wages after a great fire (Tokugawa). Wages are fixed by the ruleset in the first version.
- Partnerships that share profit and loss, in fields or in trade. An establishment has one operator, and the takings reach the same class either way.

### Holdings and credit

- A market in land or houses with a moving price. The value of a holding is fixed by rule ([M40](#m40-transfer-of-a-holding)), as wages and rents are in the first version, so a fall in house prices over a run (Babylon) waits for rents that respond.
- Laws on usury, loans written as sales or partnerships to escape an edict, the penalties an edict lays on creditors, the return of sums collected before it, and lenders who stop lending after it. The rate, the classes of loan and [M51](#m51-remission)'s effects carry what a run reports.
- Deeds, seals, witnesses, oaths, registers of debts, and the keeping of deeds and valuables by a religious house.
- Which court hears a tenure or a will, and the protection a court gives a tenant.
- Trusts made to avoid wardship, and the sale of marriages. Whether land can be left by will is a flag of its tenure ([M38](#m38-tenure)), and the sale of a wardship is in [M41](#m41-succession).
- A vote that goes with a holding. Membership of a body is kept because it carries dues and consent.
- A guarantor for a tenant, and a city's care of orphans' portions.
- The ransom of captives, by family, temple and palace in turn or by an army. It touches too few households to report. That a holding cannot be sold to pay it is a flag of [M38](#m38-tenure).

### Government

- Voting, canvassing and the procedure of councils and assemblies. An office is filled by a draw among the eligible, and consent to a tax is a delay and a share refused.
- Justice as a service: which court hears what, judges, oaths and appeals. Fines are kept as a revenue.
- Audits, controllers and searchers, the publication of tax rules, the abuses of collectors, and the hiding of property or its registration in another's name. The compliance share and the cost of collection carry what a run reports.
- Honour, statues and patronage won by benefaction, and rivalry between towns in buildings.
- The cost of lawsuits and of obtaining charters, beyond the price of a grant.
- The choosing of a ruler, and the politics of a council that can overrule him.
- The yearly certification of households by temples, barriers that check travellers and take no toll, and a householder's answering for a stranger.

### Settlements, works and population

- Battles, sieges, and the worth of a wall, moat or gun-port in defence. A scenario may remove works and standings on a date, and [M59](#m59-campaign) gives a defeat its deaths.
- The sack of a town, and rules on how many castles a lord may keep.
- Riots between towns, quarrels between settlers and earlier inhabitants over votes, the honour of founders, and the politics of allowing a fire brigade.
- A builder's liability for a house that falls, neighbours' suits over walls and pits, and suits between water leagues. They are too few to report.
- Gates shut at night, curfews, street drums and night patrols as such. The day is the step, and trade after dark is [M2](#m2-working-time)'s.
- Contagion traced from person to person. An outbreak acts on households at rates.
- The direction of the wind in a fire. A factor for the season stands for it.
- The tapping of pipes and the bribing of water-men, beyond the recoverable loss.
- Ornamental fountains, sweat baths in houses, and the ceremonies of a work's opening.
- The speed of news and of travellers who carry no freight: couriers, express messengers and signals. No mechanism reads when word of an event arrives, and a traveller without freight uses no carriage.
- Skeletons, epitaphs and registers as evidence. They calibrate [M60](#m60-vital-rates) and are not mechanisms.

## Coverage

Each sketch ends with a list headed "What the mechanisms must express". The lists below map every item of each sketch in the repository to the mechanisms that express it. The outside ruleset's list is mapped in a record kept with that ruleset. An item answered through a folded entry is mapped to the mechanisms that entry names, and an item that is left out says so. Where a sketch says it does not need an item, nothing is required of the mechanism shown.

### The common list

France's items 1 to 31 and England's items 32 to 43 are reused under the same numbers by England, Song, Tokugawa, Aztec and the outside ruleset.

- 1 Calendar with movable feasts: [M1](#m1-calendar), with [M2](#m2-working-time) for the days that close work.
- 2 Fast days and dietary substitution: [M1](#m1-calendar), [M11](#m11-need).
- 3 Money of account: [M4](#m4-money-of-account).
- 4 Share of harvest in kind, taken at the field: [M42](#m42-levy), with [M13](#m13-recipe).
- 5 Fixed money due on a parcel: [M42](#m42-levy).
- 6 Charge on a change of holder: [M42](#m42-levy).
- 7 Monopoly facility with fee in kind: [M42](#m42-levy), with [M13](#m13-recipe)'s custom form.
- 8 Labour levy: [M33](#m33-labour-obligation).
- 9 Status of person with incidents: [M25](#m25-status), with the incidents in [M42](#m42-levy) and [M41](#m41-succession).
- 10 Apportioned lump-sum levy: [M42](#m42-levy).
- 11 Per-load toll at a point: [M42](#m42-levy).
- 12 Ad valorem tax on sales: [M42](#m42-levy).
- 13 Farm of a revenue: [M42](#m42-levy)'s levy terms, with [M38](#m38-tenure).
- 14 Craft guild: [M35](#m35-corporate-actor).
- 15 Rente: [M48](#m48-loan), [M42](#m42-levy).
- 16 Lease and share tenancy: [M38](#m38-tenure), [M42](#m42-levy).
- 17 Market regulation: [M17](#m17-market), [M18](#m18-price-rule), [M12](#m12-restriction).
- 18 Dearth response: [M3](#m3-switch).
- 19 Alms: [M46](#m46-distribution), [M47](#m47-gift-and-offering).
- 20 Institutional household: [M34](#m34-institutional-household).
- 21 Carriage monopoly, or trade monopoly: [M12](#m12-restriction).
- 22 Jurisdictional patchwork: [M35](#m35-corporate-actor), [M38](#m38-tenure).
- 23 Military levy: [M33](#m33-labour-obligation), [M59](#m59-campaign).
- 24 Compulsory purchase: [M43](#m43-compulsory-purchase-and-sale).
- 25 Requisition: [M33](#m33-labour-obligation), [M43](#m43-compulsory-purchase-and-sale), [M34](#m34-institutional-household).
- 26 Common right: [M16](#m16-common-right).
- 27 Social class: [M27](#m27-class), [M28](#m28-ladder-of-wants).
- 28 Itinerant household: [M34](#m34-institutional-household).
- 29 Foundation: [M53](#m53-foundation).
- 30 Grant of standing: [M52](#m52-standing).
- 31 Change of plot: [M54](#m54-building-rule), [M65](#m65-private-building).
- 32 Customs duty: [M42](#m42-levy), [M23](#m23-gateway-and-outside-market).
- 33 Public stockholding: [M19](#m19-stockholding-rule).
- 34 Endowed trust: [M37](#m37-fund).
- 35 Bequest rule: [M41](#m41-succession).
- 36 Wage ceiling and compulsory service: [M31](#m31-term-of-hire), [M32](#m32-labour-budget).
- 37 Rural industry by putting out: [M30](#m30-occupation-and-posts), [M31](#m31-term-of-hire).
- 38 Land use of a rural unit: [M14](#m14-land-use).
- 39 Labour withheld: [M32](#m32-labour-budget).
- 40 Sale on credit: [M48](#m48-loan).
- 41 Retaining fee: [M31](#m31-term-of-hire).
- 42 Epidemic by gateway: [M61](#m61-disease), [M23](#m23-gateway-and-outside-market).
- 43 Droving: [M21](#m21-carriage-mode), [M9](#m9-good).

### Rome

Rome's items are unnumbered and are cited by name.

- Money of account: [M4](#m4-money-of-account).
- Festival days: [M1](#m1-calendar), [M2](#m2-working-time).
- Market interval: [M1](#m1-calendar), [M17](#m17-market).
- Daylight hours: [M2](#m2-working-time).
- Status of person: [M25](#m25-status).
- Status transition: [M25](#m25-status).
- Order: [M25](#m25-status).
- Class: [M27](#m27-class), [M28](#m28-ladder-of-wants).
- Ruler: [M35](#m35-corporate-actor), [M37](#m37-fund), [M27](#m27-class), [M34](#m34-institutional-household).
- Terms of hire: [M31](#m31-term-of-hire).
- Trade in persons: [M26](#m26-bond).
- Labour obligation: [M33](#m33-labour-obligation).
- Entitlement: [M46](#m46-distribution).
- Occasional transfer: [M46](#m46-distribution).
- Public stockholder: [M19](#m19-stockholding-rule).
- Price intervention: [M18](#m18-price-rule), [M19](#m19-stockholding-rule), [M3](#m3-switch).
- Levy in kind: [M42](#m42-levy), [M7](#m7-obligation).
- Direct levy: [M42](#m42-levy).
- Remittance: [M45](#m45-remittance).
- Levy on transactions: [M42](#m42-levy).
- Levy on succession: [M42](#m42-levy).
- Entry fee for office or order: [M42](#m42-levy), [M36](#m36-office), [M25](#m25-status).
- Concession: [M42](#m42-levy)'s levy terms, [M38](#m38-tenure).
- Direct collection: [M42](#m42-levy)'s levy terms.
- Works contract: [M55](#m55-work).
- Institutional household: [M34](#m34-institutional-household).
- Recruitment: [M34](#m34-institutional-household).
- Compulsory purchase: [M43](#m43-compulsory-purchase-and-sale).
- Requisition: [M33](#m33-labour-obligation), [M43](#m43-compulsory-purchase-and-sale), [M34](#m34-institutional-household).
- Visit: [M34](#m34-institutional-household).
- Discharge settlement: [M34](#m34-institutional-household), [M40](#m40-transfer-of-a-holding), [M53](#m53-foundation).
- Foundation: [M53](#m53-foundation).
- Grant of standing: [M52](#m52-standing).
- Plot change: [M54](#m54-building-rule), [M65](#m65-private-building).
- Obligatory spending by officers: [M36](#m36-office).
- Benefaction: [M47](#m47-gift-and-offering).
- Tenure chain: [M38](#m38-tenure).
- Rural letting: [M38](#m38-tenure), [M42](#m42-levy).
- Vacant property decree: [M38](#m38-tenure).
- Water network: [M56](#m56-water-network).
- Cistern: [M10](#m10-flow-good).
- Carriage tariff: [M21](#m21-carriage-mode).
- Building rules: [M54](#m54-building-rule).
- Carriage restriction: [M21](#m21-carriage-mode).
- Gateway seasons: [M22](#m22-route-leg), [M23](#m23-gateway-and-outside-market).
- Seasonal and local disease: [M60](#m60-vital-rates), [M57](#m57-ground-field).
- Census: [M39](#m39-assessment).
- Elections: [M36](#m36-office).
- Migration pull: [M62](#m62-movement-of-persons-and-households).

### France

- 1 to 31: as the common list.

### England

- 1 to 43: as the common list, with these additions.
- 5, for a due lowered to fill a vacant holding: [M38](#m38-tenure).
- 13, for a fee farm held by a town for ever: [M45](#m45-remittance).
- 17, for an assize that works as a licence fee: [M42](#m42-levy).
- 18, for a gateway opened and closed by price: [M23](#m23-gateway-and-outside-market).
- 26 and 38, for enclosure: [M14](#m14-land-use), ending [M16](#m16-common-right).
- 29, for tenants drawn from other manors: [M62](#m62-movement-of-persons-and-households), [M38](#m38-tenure).
- 40, for a price left owing by an outside market: [M23](#m23-gateway-and-outside-market), [M7](#m7-obligation).

### Babylon

Babylon numbers its own list.

- 1 Calendar: [M1](#m1-calendar).
- 2 Money of account: [M4](#m4-money-of-account), [M5](#m5-money-good).
- 3 Share of harvest in kind: [M42](#m42-levy).
- 4 Fixed due on a parcel: [M42](#m42-levy).
- 5 Labour levy: [M33](#m33-labour-obligation).
- 6 Status of person with incidents, status transition and trade in persons: [M25](#m25-status), [M26](#m26-bond).
- 7 Apportioned lump-sum levy: [M42](#m42-levy).
- 8 Per-load toll and customs duty: [M42](#m42-levy).
- 9 Farm of a revenue: [M42](#m42-levy)'s levy terms, [M38](#m38-tenure).
- 10 Lease and share tenancy: [M38](#m38-tenure), [M42](#m42-levy).
- 11 Market regulation: [M8](#m8-rate-table), [M17](#m17-market), [M31](#m31-term-of-hire).
- 12 Dearth response: [M51](#m51-remission), with [M50](#m50-recourse).
- 13 Alms: [M48](#m48-loan). The ransom of captives is left out.
- 14 Institutional household: [M34](#m34-institutional-household), [M47](#m47-gift-and-offering).
- 15 Military levy: [M33](#m33-labour-obligation), [M59](#m59-campaign), [M38](#m38-tenure).
- 16 Compulsory purchase: [M43](#m43-compulsory-purchase-and-sale).
- 17 Requisition: [M33](#m33-labour-obligation), [M43](#m43-compulsory-purchase-and-sale).
- 18 Common right: [M16](#m16-common-right).
- 19 Social class: [M27](#m27-class), [M28](#m28-ladder-of-wants), [M48](#m48-loan).
- 20 Foundation: [M53](#m53-foundation).
- 21 Grant of standing: [M52](#m52-standing).
- 22 Change of plot: [M54](#m54-building-rule), [M41](#m41-succession), [M65](#m65-private-building).
- 23 Public stockholding: [M19](#m19-stockholding-rule).
- 24 Endowed trust: [M37](#m37-fund).
- 25 Bequest rule: [M41](#m41-succession).
- 26 Land use of a rural unit: [M14](#m14-land-use).
- 27 Sale on credit: [M48](#m48-loan).
- 28 Epidemic and quarantine: [M61](#m61-disease).
- 29 Water network: [M56](#m56-water-network).
- 30 Census: [M39](#m39-assessment).
- 31 Works contract: [M55](#m55-work).
- 32 Irrigation network: [M56](#m56-water-network).
- 33 Soil salinity: the land's condition in [M14](#m14-land-use).
- 34 Flood with liability: [M58](#m58-hazard).
- 35 Obligations in kind at an official equivalence: [M7](#m7-obligation), [M8](#m8-rate-table).
- 36 Loan at interest: [M48](#m48-loan).
- 37 Pledge and debt service: [M49](#m49-security-and-default), [M26](#m26-bond).
- 38 Remission edict: [M51](#m51-remission).
- 39 Quota contract: [M38](#m38-tenure), [M42](#m42-levy), [M43](#m43-compulsory-purchase-and-sale).
- 40 Service holding: [M38](#m38-tenure), [M33](#m33-labour-obligation).
- 41 Office share: [M38](#m38-tenure), [M36](#m36-office).
- 42 Provisioning outside the market: [M29](#m29-household-consumption), [M13](#m13-recipe).
- 43 Waterways in the settlement: [M22](#m22-route-leg), [M23](#m23-gateway-and-outside-market).
- 44 Upkeep and decay of buildings: [M55](#m55-work).
- 45 Abandonment: a result of [M38](#m38-tenure), [M55](#m55-work), [M52](#m52-standing), [M56](#m56-water-network) and [M62](#m62-movement-of-persons-and-households).

### Song

- 1 to 43: as the common list, with these additions.
- 3, for the short string and the iron coin: [M4](#m4-money-of-account), [M8](#m8-rate-table).
- 6, for first refusal and the tax on a deed: [M40](#m40-transfer-of-a-holding), [M42](#m42-levy).
- 17, for a licensed broker who answers for the tax: [M42](#m42-levy)'s levy terms.
- 20, for a labour force its keeper assigns: [M34](#m34-institutional-household).
- 22, for a town with no government of its own: [M35](#m35-corporate-actor), [M52](#m52-standing).
- 35, for a household divided before death: [M41](#m41-succession).
- 37, for the state's advance against silk: [M43](#m43-compulsory-purchase-and-sale).
- 40, for state trade: [M19](#m19-stockholding-rule), [M48](#m48-loan).
- The items taken from Rome's list map as Rome's items of the same names do: market interval, festival days, daylight hours, order, status transition, ruler, census, terms of hire, entitlement, occasional transfer, public stockholder, price intervention, levy in kind, direct levy, remittance, levy on transactions, concession, direct collection, recruitment, compulsory purchase, requisition, foundation, grant of standing, plot change, institutional household, obligatory spending by officers, benefaction, tenure chain, rural letting, vacant property decree, water network, cistern, carriage tariff, building rules, gateway seasons, seasonal and local disease, and migration pull.
- Levy on succession, entry fee, elections, works contract and discharge settlement, from the same list: not used by this sketch.
- Trade in persons, from the same list: service for an advance ([M31](#m31-term-of-hire)).
- Fire watch: [M34](#m34-institutional-household), [M58](#m58-hazard).
- 44 State monopoly of a good: [M44](#m44-monopoly-of-a-good).
- 45 Claim on the state: [M7](#m7-obligation), [M43](#m43-compulsory-purchase-and-sale), [M44](#m44-monopoly-of-a-good).
- 46 Money made inside the system: [M6](#m6-mint), with notes under [M48](#m48-loan).
- 47 Office by draft or by hire: [M33](#m33-labour-obligation), [M36](#m36-office), [M42](#m42-levy).
- 48 Loan to households: [M48](#m48-loan).
- 49 Mutual-responsibility group: [M35](#m35-corporate-actor), [M49](#m49-security-and-default).
- 50 Rules of a district: [M52](#m52-standing).
- 51 Change of regime during a run: [M3](#m3-switch).
- 52 Examination: [M25](#m25-status).
- 53 Pay in several goods: [M31](#m31-term-of-hire), [M7](#m7-obligation).
- 54 Work with a hazard: [M55](#m55-work), [M58](#m58-hazard).
- 55 Refugees: [M62](#m62-movement-of-persons-and-households).
- 56 Limit on children: [M60](#m60-vital-rates).
- 57 Keeping an animal for an actor: [M33](#m33-labour-obligation).

### Tokugawa

- 1 to 43: as the common list, with these additions.
- 4 and 5, for a land tax at a rate on an assessment: [M42](#m42-levy), [M39](#m39-assessment).
- 6, for a ward's consent and its share of the price: [M40](#m40-transfer-of-a-holding), [M35](#m35-corporate-actor), [M42](#m42-levy).
- 15, for the pawn of a parcel: [M49](#m49-security-and-default).
- 18, for a closed border and a cut in brewing: [M23](#m23-gateway-and-outside-market), and a cut of [M13](#m13-recipe) on rice in every brewing recipe.
- 21, for the post-station relay: [M12](#m12-restriction), [M21](#m21-carriage-mode), [M33](#m33-labour-obligation).
- 24, for the fixed fares at which official traffic is carried: [M21](#m21-carriage-mode)'s official rate, with [M33](#m33-labour-obligation). [M43](#m43-compulsory-purchase-and-sale) is not needed.
- 26, for grass cut as manure: [M16](#m16-common-right), [M13](#m13-recipe).
- 32, for a cap on foreign trade: [M23](#m23-gateway-and-outside-market), [M12](#m12-restriction).
- 39, as petition and revolt: left out.
- The items taken from Rome's list map as Rome's items of the same names do: market interval, daylight hours, price intervention, tenure chain, rural letting, works contract, concession, water network, carriage tariff, building rules, gateway seasons, seasonal and local disease, and census.
- Entitlement, from the same list: a stipend ([M31](#m31-term-of-hire)).
- Levy in kind and remittance: [M42](#m42-levy), [M45](#m45-remittance), [M24](#m24-consignment).
- Direct levy on an assessment: [M42](#m42-levy), [M39](#m39-assessment).
- Obligatory spending by officers: the obligatory rungs of [M28](#m28-ladder-of-wants).
- Foundation by a plan with allotment by rank: [M53](#m53-foundation).
- Trade in persons, status transition by manumission, elections, benefaction, entry fees for office, recruitment and discharge: not needed by this sketch.
- 44 Assessment in a good: [M39](#m39-assessment).
- 45 Payment in a good by rule: [M7](#m7-obligation), [M8](#m8-rate-table).
- 46 Income in a good that must be sold: [M7](#m7-obligation), [M19](#m19-stockholding-rule), [M48](#m48-loan).
- 47 Standing establishment in another city: [M34](#m34-institutional-household), [M45](#m45-remittance).
- 48 Sale of a levy in a distant market: [M24](#m24-consignment).
- 49 Warehouse receipt: [M20](#m20-store), [M7](#m7-obligation), [M49](#m49-security-and-default).
- 50 More than one money: [M4](#m4-money-of-account), [M8](#m8-rate-table).
- 51 Community of holders with joint liability and control of entry: [M35](#m35-corporate-actor).
- 52 Land by status of holder: [M38](#m38-tenure), [M25](#m25-status).
- 53 Water right of a rural unit: [M56](#m56-water-network).
- 54 Bought input to the staple crop, and more than one crop a year: [M13](#m13-recipe), [M14](#m14-land-use).
- 55 Licensed quantity held as a share: [M35](#m35-corporate-actor), [M38](#m38-tenure).
- 56 Periodic redistribution: [M35](#m35-corporate-actor).
- 57 Removable ruler: [M52](#m52-standing), [M38](#m38-tenure), [M62](#m62-movement-of-persons-and-households).
- 58 Fire as a planning constraint: [M54](#m54-building-rule), [M58](#m58-hazard), [M20](#m20-store).
- 59 Loan without remedy: [M48](#m48-loan), [M49](#m49-security-and-default).

### Aztec

- 1 to 43: as the common list, with these additions.
- 7, for the marketplace as the one place of sale: [M17](#m17-market), [M42](#m42-levy).
- 8, for labour owed to and by places off the map: [M33](#m33-labour-obligation), [M45](#m45-remittance), [M34](#m34-institutional-household).
- 8 and 37, for cloth made from fibre given out: [M42](#m42-levy), [M13](#m13-recipe), [M46](#m46-distribution).
- 39, as flight and revolt: left out, with flight in a dearth under [M62](#m62-movement-of-persons-and-households).
- The items taken from Rome's list map as Rome's items of the same names do: festival days, market interval, daylight hours, status transition, trade in persons, terms of hire, labour obligation, occasional transfer, public stockholder, levy on transactions, obligatory spending by officers, benefaction, tenure chain, rural letting, water network, building rules, census and migration pull.
- Entitlement, from the same list: a table for those on duty ([M31](#m31-term-of-hire)).
- Levy in kind, arriving as stock from the outside world: [M45](#m45-remittance), shared out by [M42](#m42-levy).
- Direct levy and direct collection: [M42](#m42-levy), collected by officers under its levy terms.
- Recruitment and discharge settlement: a grant of land for deeds ([M40](#m40-transfer-of-a-holding)).
- Vacant property decree: [M38](#m38-tenure)'s standing rule of forfeiture.
- Gateway seasons: season marks read by [M22](#m22-route-leg), [M33](#m33-labour-obligation) and [M59](#m59-campaign).
- Works contract, elections, price intervention, levy on succession, entry fee for office and concession: not needed by this sketch.
- 44 Carriage by person: [M21](#m21-carriage-mode), [M22](#m22-route-leg).
- 45 Waterways into the settlement: [M22](#m22-route-leg), [M23](#m23-gateway-and-outside-market).
- 46 Commodity money: [M5](#m5-money-good).
- 47 Corporate tenure with reallocation: [M35](#m35-corporate-actor), [M38](#m38-tenure).
- 48 Land attached to a function: [M37](#m37-fund), [M38](#m38-tenure).
- 49 Levy as cultivation of designated land: [M33](#m33-labour-obligation), [M13](#m13-recipe).
- 50 Redistribution from stores: [M46](#m46-distribution), [M31](#m31-term-of-hire), [M33](#m33-labour-obligation), [M37](#m37-fund), [M24](#m24-consignment).
- 51 Redeemable bondage: [M26](#m26-bond).
- 52 Consumption restricted by status: [M12](#m12-restriction).
- 53 Rank by deeds: [M25](#m25-status).
- 54 Household processing labour: [M13](#m13-recipe), [M32](#m32-labour-budget).
- 55 Ceremonial consumption and cyclical renewal: [M28](#m28-ladder-of-wants), [M47](#m47-gift-and-offering).
- 56 Colonisation by quota: [M53](#m53-foundation).
- 57 Land making and works that change a zone: [M14](#m14-land-use), [M54](#m54-building-rule), [M55](#m55-work).
- 58 Waste as a good: [M13](#m13-recipe), [M9](#m9-good).
