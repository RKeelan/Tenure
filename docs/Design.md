# Tenure design

How Tenure is built: its technology, its architecture, and the limits it has to stay inside. The [README](../README.md) says what Tenure is for. This document is the architecture. Each subsystem gets its own specification when it is built.

## Scale and budgets

Tenure is sized for a metropolis, and every part of the design is checked against one. The design ceiling is a city of a quarter of a million people:

* 250,000 people in 60,000 households;
* 60,000 buildings holding 80,000 dwellings;
* 100,000 parcels, counting fields inside the city plane, where a field parcel is a holding or a furlong and never a single strip;
* 20,000 establishments, 3,000 shared facilities such as wells and markets, and 100 goods;
* a street graph of 20,000 nodes and 30,000 segments;
* 10,000 rural units in the hinterland, each a village or a group of them;
* a city up to 10 km across. Its plane [reaches 1 km further](specs/terrain.md#the-plane) on each side.

The reference machine is a Core i5-13500 with 32 GB of memory. On that machine, at the ceiling:

* A headless run simulates a year in 12 seconds or less on one performance core: 27 ms for each day's step, and up to 2 seconds for rebuilding travel tables. A century takes about 20 minutes.
* The server's committed memory stays under 1 GB at its peak, of which the city's state is under 512 MB.
* Play and fast-forward use one core for the simulation.
* The browser client holds 60 frames a second on the desktop and 30 on a recent phone.

A city may be larger than the ceiling, up to a supported maximum of 1,000,000 people, about the size of Imperial Rome. At the maximum, the counts of people, households, buildings, dwellings, parcels, establishments, facilities, streets and rural units are four times those above, while the number of goods and the size of the city plane stay the same. At the maximum, each budget may grow in proportion to the city, to four times its value at the ceiling and no more: a year in 48 seconds, 108 ms for each day's step, and 2 GB for the city's state. So no part of the system may cost more than in proportion to the size of the city. The client's budgets are set by the device, not the city, and do not change.

The section on staying inside the budgets divides these among the parts of the system and says how they are measured and enforced.

## The shape of the system

Tenure is a Rust workspace and a TypeScript web client.

* `tenure-core` holds the data model: the city document, the ruleset, geometry, identifiers, queries and static validation. It has no simulation in it.
* `tenure-sim` is the simulation. It is a library with no file, network or thread code of its own: it takes a city, a ruleset and commands, and advances the city a day at a time.
* `tenure-gen` generates filler: parcels, buildings and establishments for the parts of a city nobody authored.
* `tenure-draw` draws the flat maps as SVG.
* `tenure-server` holds one city in memory, runs the simulation on a thread of its own, and serves the client over HTTP and a WebSocket.
* `tenure`, the command-line program, exposes every command and query, either against a city directory on disk or against a running server.
* `client/` is the web front end, in TypeScript with Three.js, built with Bun.

Rust is the choice for the server because the simulation is the performance-critical part. The client uses Three.js with and WebGL 2 as the renderer. Merged meshes and a few thousand instanced figures are within what WebGL 2 does well. WebGPU was considered but rejected because:

* It is still described as experimental, and it costs more processor time for each separate object than the WebGL renderer does.
* What WebGPU adds is compute shaders, which could animate and cull walkers on the graphics processor. They are faulty in Chrome on the phone's graphics processor, a PowerVR, whose WebGPU support is new.
* On that phone WebGPU runs on the weaker of its two graphics drivers.

The WebGPU renderer does not run the WebGL renderer's custom shaders, which have to be rewritten in Three.js's node language. So that a later move stays cheap, the client keeps its custom shaders few and in one place. The case for moving is a desktop limited by its number of walkers, which the first client milestone will show.

The server listens on the loopback address only, over plain HTTP. The phone reaches it through Tailscale Serve, which supplies HTTPS and limits access to the developer's own devices. The server has a configured list of allowed origins, the loopback address and the Tailscale name, and checks it on every request that carries a command as well as on the WebSocket, so a web page open in the desktop's browser cannot send commands to it. There are no accounts or passwords in the game.

The parts that are specific to Windows, which are job objects, named kernel objects and driving Edge, sit behind one platform module in `tenure-server`. Everything else builds and is tested on Linux as well, so continuous integration is not tied to Windows.

The simulation runs only on the server. Because `tenure-sim` does no input or output, it could be compiled to WebAssembly later to run in the browser, but nothing depends on that.

There is one user. Several clients, such as the desktop, the phone and an agent, can be connected to the same city at once, and they are views of one session.

## Data

### The city document

A city is a directory of text files, which is what makes it readable, editable and comparable in git. It holds everything about the place that is authored or generated ahead of a run. Its model has these parts:

* one flat plane in metres per city, with x east and y north, and coordinates stored as whole decimetres;
* layers, each a collection of features of one kind with a fixed schema, where a feature refers only to its own layer and the layers beneath it;
* streets as a graph of shared nodes and segments, with positions along a street, a wall or a frontage given as a feature, a side and an offset;
* a stable kebab-case identifier on every feature, never reused;
* a status of canon, placeholder or generated on every feature;
* an optional external reference on any feature, such as a floor plan file or a row in the setting's own tables, which the game stores and reports but does not interpret.

The layers, from the bottom:

* the physical layers: districts, terrain, water, fortifications, streets, the cadastre of blocks and parcels, and structures;
* the region: the rural units that feed the city, the gateways where their roads and rivers enter the plane, the routes between them, and the channels that water them;
* dwellings, where a structure holds more than one;
* actors: the corporate bodies of the city with their offices and levies, and authored households, which are the named people of a setting and bodies such as a garrison of a stated size;
* holdings: who owns each parcel, dwelling and rural unit and under what tenure, and who occupies it where an author has said so;
* establishments: what is produced or done where, and who runs it;
* the gazetteer of named places;
* the mix of finishes with which the town is drawn.

The upper layers are in the document so that a builder can state specific facts: that a named family holds a named house, that a citadel has a garrison of four hundred, that these manors belong to that abbey, etc. For the rest of a city, `tenure-gen` generates the place up to its establishments and their owners. Ordinary households and people are never in the document. They are created when a run is populated, from the seed, and they are run state. So an owner or operator in the document is either an actor or left open with a tenure and a kind of owner, such as owner-occupied or let by a private landlord, and populating a run assigns ordinary households to the open ones.

Each layer is a JSON Lines file with one feature to a line, sorted by identifier, so that a change to one feature is a change to one line. Generated features are kept in separate files from authored ones, one file per block for the layers inside blocks and one per layer otherwise. Generated features are stored, not regenerated on load, so that a change to the generator cannot silently change a city. A generated feature's identifier is derived from its block's identifier, a generation counter stored on the block, and an index, so regenerating a block never reuses an identifier.

Terrain is authored as terraces, spot heights and breaklines, as text. The game bakes these into a height grid with 4 m cells, in integer arithmetic by a specified interpolation, so the same terrain always bakes to the same grid. A scenario map can supply a height image in place of authored terrain.

### The run state

The people, stocks, prices and balances are the run state, which changes every simulated day and is too large and too volatile for text in git. Everything created during a run, including people and households, has a 64-bit identifier that is stored and never reused.

A simulation never writes to the city document. A run has its own version of the place, which only commands change. Whatever else a run does to the place is run state laid over that version's features: who holds each holding, under what charges and divided into what parts; areas of land by kind in the rural units; assessments; the progress and condition of every structure, from which derelict and ruined follow; and the buildings that holders build, divide and join of their own accord. A feature of the document may be planned, with a builder whose fund builds it during a run.

A snapshot is one binary file, compressed with zstd, and it is self-contained: it holds a copy of the place and of the ruleset, as well as the run state, so loading it needs nothing else but a tileset to draw with. It also records the hashes of the document and ruleset the run started from, the seed, and the versions of the game and the snapshot format. Each table in a snapshot has a schema version and missing columns take defaults, so that a newer build can load an older snapshot. [Snapshots](specs/snapshots.md) specifies the file, and which older ones a build loads. Continuing a saved run under a changed ruleset is an explicit command, never something that happens on load. A switch the ruleset declares is not a change of ruleset: its value in force is run state, changed by the scenario, by a command or by an actor's rule, and journalled as a command is.

Commands are written to a journal on disk as they are applied, each with the day it took effect, in segments named for the snapshot they follow and pruned with it. The journal is for reproducing a run and reporting a bug, not for loading.

### How rows are stored

Inside the program every feature and every entity is a row in a table of plain values, one column per field, addressed by a compact handle. The rules for rows are the same everywhere, because every system is written against them:

* A handle is a slot and a generation, and it is stable for as long as its row lives. When a row is removed its slot is freed and its generation raised, so a stale handle is detected and never reaches another row. Freed slots are reused, lowest first, which keeps reuse deterministic. A table's size therefore follows the number of live rows, not the length of the run: a shipment that arrives or a household that ends gives its slot back.
* Tables are reordered only on load, when every reference is rewritten. Nothing in a result depends on which slot a row occupies.
* Identifiers, not handles, are what is stored in files and snapshots and sent in commands and messages.
* The place's tables are held in fixed-size blocks behind shared pointers. An edit copies the blocks it changes and no others, so other threads can read a consistent version of the place without locks and without the place being copied.
* A person is addressed as a household and a slot within it, so a household's members are stored together. Anything that refers to a person across days, such as a scheduled event or an employment, stores the person's 64-bit identifier and resolves it through an index.

### How the two are used

In Builder mode the document is the work product. Commands that edit the place change the document on disk when they complete. An edit that touches several files is one transaction: the server writes the new files beside the old, records the set in a journal file, renames them into place and removes the journal, and a load that finds a journal finishes or undoes the interrupted edit.

Agents, editors and git also change these files. Before every edit, and at the start of every run, export and assessment, the server checks the size and modification time of every file in the directory and hashes those that differ from what it loaded. If anything has changed, it refuses, reports which files, and offers a reload, which discards the run in progress. A lock file keeps a second `tenure` process from opening the same directory and directs it to the server. Runs in Builder mode are disposable.

In Scenario mode the document is the scenario's starting state and play never writes to it. Everything the player builds is in the snapshot, and a saved game is a snapshot file.

### Rulesets

A ruleset is a directory, loaded from a path, with a manifest that names it and gives the number of the ruleset format it is written for. The format is the interface between the game's repository and any repository that holds a ruleset. The game publishes a JSON Schema for the format, so agents can write rulesets against it, and refuses a ruleset written for a different format number with an error that says what changed. The format is specified in [docs/specs/ruleset.md](specs/ruleset.md).

A ruleset contains:

* goods, each with its unit, which is an SI unit or a count, and the mass on which its carriage is charged; a flow good, such as water at a well, is a daily capacity that is never stocked;
* the money of account: its named units, their ratios and a base unit finer than any coin, and any good that is money at a par;
* building types, recipes, and occupations with their terms of hire;
* kinds of tenure;
* statuses of person, in up to six dimensions, such as freedom, citizenship and order, or estates, such as nobility, clergy and commons;
* classes, and the rule by which a household's class is set and changes;
* kinds of corporate actor (a commune, a guild, a chapter, a lord) and their offices;
* levies and transfers: who gives what to whom, on what base, at what rate and when;
* switches: named choices, such as a market's charter or a measure against dearth, whose value can change during a run;
* the numbers: yields and how they vary from year to year, wages, rents, household sizes, fertility and mortality, disease parameters, carrying capacities and the costs of carriage by road, river and sea;
* priors for plausibility and for generation, such as street widths by street rank, plot proportions and building types by location;
* thresholds that turn a metric into a finding;
* ground fields and hazards: what makes each field, what lessens it and what it harms;
* a calendar: its seasons, feasts and due dates, and for an invented world its own year, months and weeks;
* a tileset.

A historical ruleset describes the economy and institutions of a period across a broad region, such as High Medieval Latin Europe, rather than those of one city. Its goods, levies, tenures and military obligations are stylised systems that apply roughly anywhere in that region. Its numbers are calibrated on a reference region whose sources are good, and that region's institutions serve as examples. A historical ruleset gives its dates in the modern calendar, or in the Julian calendar or a lunisolar reckoning, which the simulation converts by a fixed set of calendar algorithms. Every ruleset gives quantities in SI units; a period's own measures are used only to read its sources.

Rulesets are JSON, like city documents, so one set of tools serves both. Any number in a ruleset may carry a note and a source, and reports can cite them.

A ruleset configures mechanisms; it does not contain code. The simulation implements a fixed set of mechanisms, and a ruleset supplies their instances and parameters. There is no scripting language. Scripts would make the simulation slower and harder to keep deterministic, and they would let a ruleset hide an era's assumptions in code where the game cannot check them.

The set of mechanisms is derived from an initial set of rulesets, before the document's upper layers or the simulation's tables are defined. Each is written first as an untuned sketch covering food supply, labour, tenure and taxation, and who shaped a settlement and how it grew from small to large. Among them, Imperial Rome and High Medieval France have to find homes for a grain dole, slavery, tax farming, an aqueduct, seigneurial dues, tithes and guilds. The sketches record their periods in detail, as research, and the mechanisms are the smallest typed set that expresses them, by one rule: a mechanism enters the simulation only if it changes something a run reports, such as who eats, where money goes or who can live where, or if a builder or player can act on it. Anything else is folded into a parameter of another mechanism or left out. A ruleset kept outside the game's repository uses the same mechanisms. The set is specified in [docs/specs/mechanisms.md](specs/mechanisms.md).

## Simulation

### People, households and establishments

The simulation tracks every person: age, sex, status, occupation, health and household.

The household is the unit that decides and acts. It occupies a dwelling, earns, buys, eats, pays rent and dues, falls sick and moves away. A building holds one dwelling or many, as a Roman insula does. A household includes its resident dependants, such as servants, apprentices and slaves, each with a status. An institutional household is one whose members are not kin and whose keeper is a corporate actor: a garrison, a religious house, a hospital, a college. An ordinary household may be attached to an institutional household, or held under a bond by another household, and stays an ordinary household. Households form and end on the monthly calendar, through marriage, children leaving, death and inheritance.

An establishment is a unit of production or service in a building or on a field, such as a bakery, a smithy, a well, a market or a holding of arable. A household or a corporate actor runs it. Its posts are filled from sources in a stated order, such as the household that runs it, an institutional household, labour owed, and hire, so that work done by slaves, by service or by soldiers is not paid as wages. Corporate actors own property, collect levies, fill offices and pay for walls and garrisons.

### Status and class

A ruleset defines status and class separately. A person has a status in each of the ruleset's dimensions of status, up to six, such as freedom, citizenship and order, or an estate where the ruleset has estates. Status is legal standing: the rights, obligations and law they are under, and the levies they owe. A household's class is social standing, and it governs how the household lives: its dwelling, its consumption, its make-up and its ladder of wants.

A class belongs to an estate where the ruleset has estates, and is defined by occupations and tenures, or by the lack of them, as for the destitute and vagrants. Each class has:

* a precedence, which says who defers to whom, kept separate from the class's typical income and wealth, since a physician may rank above a richer merchant;
* grades, where it has them, such as apprentice, journeyman and master;
* the dependants its households typically keep, such as servants, apprentices and slaves;
* its ladder of wants;
* the dwellings it seeks, each a kind of building and a share of one: a whole house, a floor, a room or a bed in a lodging house;
* where it tends to live: on a main street's frontage, in the back lanes, in the outer wards or outside the walls;
* a band of wealth, such as poor, middling or rich, which the buildings built for its households have, and optionally richer bands for those of its households that prosper.

The ruleset sets how a household's class is fixed: by birth, with very little movement between classes, or by one ordered rule that combines occupation, tenure and wealth, tried from the highest precedence down within what the household's status allows, as when a rich merchant enters a town's patriciate above the classes defined by craft. Wealth is money, goods at their reference prices and holdings at their value, with debts owed to the household added and debts it owes taken away. It and the household's yearly income are read only at an assessment and in the yearly test of class. Where class can change, it is re-evaluated yearly, and a household whose class changes looks for a dwelling to match. Moving house and crowding follow from this rather than being set.

Class shows in how a building is occupied as well as in what is built. The same row house may hold one wealthy household, with its business below and its servants in the attic, or several poor households, each renting a floor or a room. So when a run is populated, a building whose dwellings the document does not give is divided into dwellings to suit the classes of the households placed in it, within the limits of its building type.

### The day is the step

The simulation advances one day at a time, and its state changes only between days. Within a step, systems run in a fixed order:

* queued commands are applied;
* the calendar raises what is due: a season, a harvest, a levy, a feast;
* the day's share of the monthly work is done, and then its share of the weekly work;
* hazards are resolved, and households that turn out to fight a fire lose the hours they spend on it;
* establishments produce, from the labour assigned to them, their inputs and their recipes;
* carriage is allotted among shipments, and goods move, paying the tolls on their way;
* households buy at their markets, paying any tax on the sale, and prices adjust;
* households consume food, fuel and water, and shortfalls accumulate as hunger and cold;
* health events that fall on this day take place;
* levies, wages, rents, loans and upkeep that fall due are paid;
* totals and metrics are rolled up.

Slower processes run on weekly and monthly passes, which are fixed spans of 7 and 28 days counted from the start of the run, independent of the ruleset's calendar. Matching workers to jobs, and households to the well and church they use and to one market for each group of goods, is weekly. Births, ageing, household formation, migration and the rural units are monthly. Harvests and annual levies are yearly. Each household and rural unit does its weekly and monthly work on a day set by its identifier, so the load is spread evenly.

Two rules keep the step cheap. No daily system visits every person: daily work is per household or per establishment, and people are touched by scheduled events and on the weekly and monthly calendars. When a person falls ill, for instance, the day of recovery or death is drawn once and filed under that day, and the daily step handles only the events filed under today. And no daily system searches for a path for a household or a shipment.

### Time and distance

Distance matters in the simulation because it costs hours. Each able member of a household has a day's working hours. The household's regular trips, to the well, the market and its work, draw on those hours at their travel times. What is left goes, in order, to labour owed, to its own holding or establishment, and to hire, and a ruleset may name the rung of a class's ladder of wants at which a household offers no more day labour. Hours are conserved like goods: for each labour group of each household, the hours available equal the hours assigned plus the hours idle, every day. A district whose only well is 600 m away loses labour to water-carrying, and a well has a capacity in draws a day, beyond which households go short or go further.

Hours are allotted when trips and jobs are matched, weekly, and again for a household when a death, an illness, a move between households or an edit changes its position. A fire takes hours on the day from the households that turn out to fight it, idle hours first, and the work they leave is lost. The result is a column of labour for each establishment, which the daily step reads.

Carriage works the same way. A carter with a cart has a load and a day's hours, so the number of trips a day falls as the distance grows. Each day, carriage is allotted among the shipments waiting before any goods move. A shipment that cannot be completed in a day is goods in transit, held as state until it arrives. Labour and carriage are reserved before they are used, so nobody is in two places and nothing is delivered that could not have been carried.

### Travel

Street nodes are grouped into a few hundred zones, each a connected set of neighbouring block faces. For 500 zones the simulation keeps two tables: the travel time between every pair of zones, and for each zone the next step towards it from every node in the graph. Together they are about 12 MB. The second table makes any route a walk through a table, so nothing caches routes. A street segment is land or water, and a city with water segments, such as canals, has a second pair of tables for carriage by boat. A city with streets that its carts cannot use, such as footpaths and stairs, has another pair for carts. These two pairs have at most 250 zones each. [docs/specs/travel.md](specs/travel.md) specifies travel.

Short trips do not use the zone table. Households are assigned to facilities with small catchments, such as wells, by one exact search outward from all the facilities of a kind at once, respecting capacity, and the exact travel time is stored with the assignment. The zone table serves the long trips, to work and to markets across the city, with a correction at each end for where the place lies in its zone and the direction in which the trip goes. A test compares zone travel times with exact ones on the synthetic metropolis, and requires 95% of them to be within 10% or one minute, whichever is more.

The tables are a function of the street graph, of which segments are open, of the works on them and of congestion. Congestion is computed once a simulated quarter from the assignments and the carriage of the week before as a flow on each segment, and each segment's flow is reduced to one of a few bands, with a margin before it changes band, so that a settled city's bands rarely change. The tables are rebuilt when the graph is edited, when a segment opens or closes, as when its season ends or a bridge on it fails, and when a segment changes band or the works on it have worn. For congestion and wear that is no more than once a simulated quarter.

A rebuild runs on a worker thread, with a budget of 500 ms at the ceiling, but when it takes effect is fixed in simulated time. An edit to the street graph and the tables rebuilt for it take effect at the same dawn, as do the reassignments and cancelled shipments that follow from it, and the simulation waits at that dawn if the worker has not finished. The worker's speed changes how long the wait is and never what happens. The tables are not saved. A snapshot holds the bands and the state of the works that the tables in force were built from, and the current ones, from which any pending rebuild is made. The tables are rebuilt from those on load.

The flow is computed by a worker through the next-step table and takes effect at a fixed dawn in the same way. The exact search for a kind of facility runs again only when the tables are rebuilt or a facility of the kind opens or closes, and its result is kept for every node. From that, each kind is given out to the households once a week, on its own day. The flow and the giving out are counted in the day's share of weekly and monthly work. What the step never does is search for a path for one household or one shipment.

### The economy

The economy is specified as a circuit: for each kind of actor, what it receives, by what rule it spends, and what it does with a surplus and a deficit. Every implementation decision about money has to keep the circuit closed.

* Households earn wages and the takings of the establishments they run. They spend on needs in a fixed order of priority, as far as their money goes, and pay rent, dues and levies. A surplus is spent further up its class's ladder of wants. A deficit is met by the steps the ruleset gives the household's class, in order, such as selling stock, borrowing, pledging or selling a holding, and sending a member into service. What the steps do not meet becomes arrears, and then eviction or leaving the city.
* Establishments buy inputs, pay wages and pass what remains to whoever runs them. One that cannot cover its wages sheds labour and then closes. A household with the occupation and the capital opens one where a district is poorly served and the expected takings repay the cost.
* Corporate actors receive rents, dues and levies, and spend on wages for their offices, on upkeep and building, and on the consumption of their own households. An actor keeps its money and goods in funds, at least one, so that a revenue can be tied to a charge and an endowment kept from general spending. Each kind has a rule in the ruleset for a surplus, and for a deficit an ordered list of steps, such as cutting charges, paying short, raising a rate, an extraordinary levy and a forced loan, ending in arrears.
* Rural units sell their surplus and are paid for the cart legs of its carriage. They buy the city's manufactures with what they hold above a target balance, and pay rents, tithes and dues to the actors in the city who hold them, which is how much of a city's food was paid for.
* The outside world is one account. Trade beyond the hinterland passes through it at prices set by the ruleset or the scenario, or moving with the harvest in the outside market's own region, limited by the capacity of each gateway, and it is paid for carriage by river and sea. It also makes and receives transfers for which nothing is paid, such as tax grain, tribute and remitted taxes; an actor may be seated there; and persons cross it by rule, as slaves, captives and visitors do. Unlimited imports are an explicit option in Builder mode, and every report states how much the city depended on outside trade, its fiscal balance with the outside world, and the persons who crossed it.
* The issue account is where money is created and destroyed. During a run that happens in two ways only: a money good, such as silver or cacao, converted at par, and a mint under a quota. The money in existence when a run starts is also entered against this account. It and the outside world are the only places money enters or leaves the system.

Debts are rows of one ledger of obligations. A row has a debtor, a creditor, an amount, a due date and a denomination, which is money, a good, a reckoning unit or a day of labour. Rents, wages, levies and loans fall due as rows, each settlement is a conserved transfer, and what is not paid stays on the ledger as arrears.

Goods are always somewhere: in an establishment's stock, in a household's, on a market, or in a shipment. Every stock has an owner and a store, the same by default, so that a lord's rice can lie in a merchant's warehouse. A flow good, such as water at a well, is a daily capacity that is allotted, used that day and never stocked. Trade follows the goods. Carriage brings goods from producers, stockholders and gateways to each market, as far as the day's carriage allows, toward the level that market's buyers usually take. A household buys at the market it is assigned to, from the stock on that market, with the hours of the trip already allotted. When a market is short, its stock is rationed among its own buyers in proportion to what they sought, and what is unsold stays on the market.

There is one price for each good in the city, in a fixed-point form finer than the base unit of money, and each good has a price rule. A good made from another may be priced from the cost of its inputs plus an allowance, as bread from grain; a good an actor monopolises has the price the actor posts; and the money good stays at par. Otherwise the price moves each day by a damped step, set by the supply of the good against a target, and the ruleset gives the damping. Supply is what owners would sell: the stock for sale in the whole city, whether or not it has been brought to market, together with goods in transit and the surplus that rural units hold and would deliver at the current price. What a buyer keeps for its own use is not supply. The price is not capped at the landed cost of imports: imports lower it only by arriving, through gateways of limited capacity, so a dearth can drive it far above that cost. For a good that is harvested, or made at home or in the country from such a good alone, as threshed grain and new wine are, the target is the days remaining until the next harvest plus a carry-over, so the price is lowest after the harvest and rises as the stock is eaten, without collapsing each autumn.

A harvest arrives once a year and has to last. Stockholders, such as merchants, granaries and households themselves, release stock at the rate that would make it last to the next harvest, and faster as the price rises. Harvests vary from year to year, with the variation and its correlation across the hinterland given by the ruleset, since a run of bad years is what a food supply has to survive.

Wages and rents are fixed by the ruleset in the first version, by occupation and by tenure and class of dwelling. Each occupation states its terms of hire: by the year with keep, as for servants and farm servants, or by the day, as for casual labour. How many days a worker is paid for follows from hiring and is not a parameter. The value of a holding and the price of a person are fixed by rule in the same way, and no price responds to the quantity of money, so whatever creates money is bounded by data. Wages, rents and values that respond to supply are further feedback loops, and are added once the first is stable.

Money and goods are integers in the units the ruleset declares, with one stated rounding rule for a price times a quantity. Money is money of account, as the period's own records kept it, and the simulation does not model coins. Goods are measured in SI units and held in thousandths of the unit, so that a daily ration loses nothing to rounding, or counted where they are discrete, such as tiles or livestock. Balances of money and stocks of goods are kept for each household, establishment and fund of an actor. Every movement is also added into totals by district, category, kind of actor and period, and those totals are the reports: the gap between the garrison's pay and the toll receipts is the difference of two of them. Production, consumption, spoilage, the outside world and the issue account are accounts like any other, so the conservation of money, of each good and of labour hours is an identity the test suite asserts every day of every test run.

Individual movements are not stored. To trace one household or actor in detail, the run is replayed from the nearest snapshot with tracing switched on for it.

### The hinterland

A city is fed by the surplus of a region far larger than itself, and the size and shape of that region are among the things the simulation exists to find out. The hinterland has two levels.

Fields inside the city plane are ordinary parcels worked by ordinary households. A village in Scenario mode starts this way, with its food visibly grown around it.

Beyond the plane, the country is a set of rural units, each stepped monthly. A rural unit is a small set of rows, bounded by the ruleset's declarations: land by kind and holder; stocks by owner; people by age band, sex, status and labour group; households by tenure and class, with their debts as totals; and one value for each ground field. Harvests are filed under their dates. Channels in the region may water rural units in a stated order. It keeps back seed and feeds its own people first, loses some of what it stores, and offers the rest. Each unit has a route to a gateway, made of legs by road, river or sea. A leg has a cost of carriage, a transit time, and a capacity each month that comes from the carts, boats and people working it, so a remote unit cannot send more than its route can carry or sooner than it can arrive. Each month a unit sets a rate of delivery for the month ahead, sending surplus only when the city's price covers the carriage. Grain therefore comes a long way by water and a short way by cart, as it did. From the gateway, goods are carried in by carters the simulation tracks. Migrants to the city come from the rural units' populations.

### Fields and hazards

Quantities that vary over the ground are fields the ruleset declares, each with its sources, what lessens it and what reads it: water contamination, crowding, fire risk, and an endemic disease such as malaria near standing water. Inside the plane they are grids with 8 m cells. Each is divided into tiles, only tiles that contain something are stored, and only tiles marked as changed are recomputed. Each grid has its own schedule: contamination weekly, crowding monthly. Scheduled recomputation is spread across the period by tile, so no one day carries it.

A fire is resolved as an event local to where it starts. It advances in hourly steps through adjoining buildings, against the response the district can muster, until it is out, and it touches only the buildings it reaches. The hourly record is kept for that day so the fire can be watched. A flood and the failure of a work, such as a dyke, are hazards of the same kind, resolved at once for the tract they strike, which may include rural units. The harvest reads the flood, so a broken dyke and a lost crop are one event.

### Determinism

The same snapshot and the same commands give the same result on the same build of the game.

* Random numbers are a function of the seed, an entity's 64-bit identifier, the day, the purpose and a counter, never a shared generator. A feature of the document is keyed by a hash of its text identifier.
* Where entities compete, for a short good, a vacancy, a dwelling or a place at a well, the system gathers all claims, resolves them in an order set by identifier or by a random priority keyed on it, and then applies the result. No outcome depends on the order rows happen to be stored in. [docs/specs/claims.md](specs/claims.md) specifies how claims are resolved.
* Commands take effect at a day boundary, and the journal records which.
* Work done on other threads takes effect at a point fixed in simulated time.
* Nothing depends on the iteration order of a hash table.
* `tenure-sim` does not call the platform's mathematical functions, whose results differ between systems. It uses integers, or the pure-Rust `libm`, enforced by a lint.

A test runs a city straight through and again with a save and reload in the middle, and requires identical results. Another runs a city for centuries with steady turnover of households and shipments and requires that memory stop growing.

Recorded runs are used for one purpose: confirming that a change meant to alter nothing altered nothing. Rulesets and reference cities are tested against expected ranges, which survive changes to the simulation.

### Findings and assessment

Static validation and the simulation report in one format: a finding has a severity, a code, the features it concerns, the numbers, and a message written for an agent to act on. The format and static validation are specified in [docs/specs/validation.md](specs/validation.md).

Static findings come from four tiers. The first three are geometry, topology and plausibility against the ruleset's priors. The fourth is balance, computed from the document and the ruleset with no simulation: the food the city needs against what its region can grow and carry in a year, its revenues against the cost of its walls and garrison, its people against its wells. The balance tier answers the first questions about whether a city could work as soon as the city is drawn. Its figures are bounds under stated assumptions, not predictions. A city that fails a balance cannot work. One that passes can still starve in the simulation, through the timing of the harvest, the cost of bread or a bottleneck at a gate. The simulation is checked against the bounds: a run that feeds a city the balance says cannot be fed has a fault in it.

Dynamic findings come from metrics crossing the ruleset's thresholds during a run. One run is one sample, and its first years reflect how the city was populated, so a city is assessed by a fixed procedure. The `assess` command populates the city from the document and ruleset, runs for a stated number of years with findings suppressed, measures over a further stated number of years, repeats this for several seeds, and reports each metric as a median and a range. At the ceiling, five seeds of thirty years is about half an hour of one core. On request it reruns with chosen ruleset numbers perturbed, to show which numbers a finding depends on. Each perturbation is a full rerun, and a request is limited in how many it may ask for.

In an assessment the place is fixed and the population responds. Nothing is built: actors keep up what they have, and their rule for a surplus applies to what they would otherwise have spent on building. People die, leave and arrive, so the findings include the gap between the people the city was drawn for and the people it sustained.

The simulation is tested by experiment as well as against the record. The historical rulesets carry reference cities with expected ranges for density, mortality and grain consumed per head. Until generation exists, the reference cities are hand-made towns of a few thousand people, and checks at the scale of a city wait for it. Beside those, tests close a gateway, halve a harvest, withhold wages, foul a well, and remove an input, and check the direction, size and timing of what follows. Two further tests guard the circuit: the money held by each kind of actor settles into a stable band over a long run, which a town that remits taxes reaches by earning the money back through exports or the outside actor's spending in it, and under constant harvests the price of grain does not swing with the month and is lowest after the harvest.

## Server and protocol

The simulation thread is the only writer. Commands reach it as messages and are applied at day boundaries when the clock is running, or at once when it is paused. An edit made while the clock runs shows on the client immediately, marked as pending, and counts from the next dawn. A command that removes something, such as a demolition, carries its consequences in the same command: occupants are displaced, stocks are lost or moved, shipments are cancelled, and assignments are redone.

Because an edit to the place copies only the blocks it changes, worker threads read the current place without locks. Exports, validation, table rebuilds and the extraction of chunks run on workers. Small queries about the run state are answered by the simulation thread between days, within a limit on the work each may do. Reports are built from the totals and metrics, which are published after each day.

Every action is a command: a typed value that the command-line program, the WebSocket and the tests all construct in the same way. The web client has no private way to change the city. Commands and their results are JSON and are delivered reliably and in order. The TypeScript types for commands, queries and messages are generated from the Rust types.

The plane is divided into chunks 256 m on a side, and a feature belongs, whole, to every chunk it touches. A client subscribes to the chunks its camera can see and receives, for each:

* its features, with a version, sent again in full when the version changes;
* the state of its buildings, such as occupied, burning or derelict, as a whole versioned record and never as a difference;
* the walkers crossing it, when the clock is at a watching speed.

It also receives city-wide figures for the interface a few times a second. Because every view update is a complete, versioned replacement, the server keeps only the newest one waiting for each client and each chunk, and a client that falls behind or reconnects is simply sent the current versions. View data is in a compact binary encoding.

The distant city is not drawn from chunks. It is a hierarchy of merged meshes, each level covering four times the area of the one below, in which a building is its footprint raised to its height with a roof colour. The tileset's rules play no part in it, so only the client ever generates detailed buildings. A worker on the server builds each mesh from the [effective building records and validated palette](specs/presentation.md) and stores it on disk, rebuilding it when its geometry or colours change. The client fetches meshes over HTTP by version and the browser caches them, so the first sight of a metropolis does not wait on thousands of chunks.

Pictures for agents come from the same client. A render command drives the copy of Microsoft Edge that ships with Windows, headless, over its debugging protocol. One browser is kept alive between requests and closed when idle. It runs with a profile directory of its own, so it never joins a browser the developer has open, and with the graphics processor enabled, since headless Edge otherwise draws in software. The client signals when everything in view is meshed and textured, and the picture is taken then, at a fixed time of day and season unless the request says otherwise. The flat maps do not need a browser: `tenure-draw` draws them from the city document.

## Client

### Walkers

The townspeople on the streets are not simulated step by step. At dawn the simulation computes the whole day. Its results, together with the assignments and the seed, determine every trip: this member of that household fetches water from that well at this hour, this carter takes four quarters of wheat from the east gate to that granary. A walker on screen is one of those trips being played back, so every figure the player sees is a tracked person on real business. A person who dies that day walks until the hour of their death.

Trips are evaluated only at watching speeds, when a client is close enough to see people, and only for what is in view. Every trip runs between two zones, and the travel tables give the zones each pair's route passes through. So for the zones a client can see, the server knows which pairs to look at, evaluates the trips of those pairs as their departures come up, and sends each to the client as a route, a start time and a speed. The client animates it. When more trips cross the view than the device can draw, the server sends a sample of them. Every figure is still a real trip, and there are simply fewer of them. In fast-forward and in headless runs trips are never evaluated.

Trips are a presentation of the day and never feed back into it. The simulation gives the same result whether or not anyone is watching, and at any speed.

Evaluating trips runs on a worker, with a budget of half a core at the ceiling. It is measured at the first client milestone, for which the simulation's stand-in systems produce trips at the rate the finished simulation will.

### Drawing

The camera goes from the whole city to one street, so what is drawn depends on distance:

* near the camera, buildings in full detail and people as animated figures;
* at middle distance, simplified buildings and people as flat figures or dots;
* far away, the merged meshes and no people, with activity shown as an overlay.

A medieval city's parcels are irregular, and Builder mode places specific buildings on specific lots, so buildings cannot be a fixed set of models on a grid. A building is generated from its footprint, its type and a seed. The server holds what the simulation depends on: the footprint, the height and the entrances where trips begin and end. The client generates the mesh in a worker, as chunks come into view, from the tileset's rules: walls raised from the footprint, one of a few families of roof, and doors, windows and chimneys placed by rule. Landmarks can be whole models. The first version of the rules is deliberately small and is tested on irregular and concave footprints before it grows.

The [tileset format](specs/tileset.md) defines building and work rules, materials, parts and landmark models. Meshes use glTF with Meshopt compression and textures use KTX2, which lets them stay compressed in graphics memory. Because ten thousand houses share one set of rules, the first download is at most 30 MB, including the allowance for figures and their animations.

People are drawn with instancing: one draw call per kind of figure, with the animation baked into a texture and read in the vertex stage by a custom shader.

A web page cannot measure its own memory, so the client's budget is set in things it can count: the bytes of geometry and texture it has allocated, the chunks it holds at each level of detail, the triangles and draw calls in a frame, and the figures drawn. Each has a limit for each kind of device, and the client disposes of what leaves view to stay inside them. The starting limits are 5,000 figures and 512 MB of geometry and texture on a desktop, and 500 figures and 128 MB on a phone. The client also measures its frame time and lowers shadow quality, drawing distance and the cap on figures to hold its frame rate.

Lighting is computed live, so time of day and season can change. The phone gets the same client with lower limits. If full play proves too much for it, watching and light editing are an acceptable result.

## Staying inside the budgets

### What makes the simulation fast

* State is held in tables of plain values processed in passes, with a household's members and a building's dwellings stored together.
* The step is a day, households and establishments are the units of action, and no daily system visits every person.
* No path is searched for a household or a shipment during a step.
* Slow processes are spread across the days of the week and month.
* Nothing grows without limit. Movements are totals, caches have byte budgets, queues have fixed lengths, the command journal is pruned with its snapshots, and metrics older than the current year are written to disk.

27 ms on a performance core is about 1,800 processor cycles for each household each day, across every system, which is a handful of cache misses. The systems therefore have to read their own columns in order and avoid following references from row to row.

### The allocation

The day's 27 ms is divided as a starting allocation, revised as the systems are measured:

* production: 4 ms;
* carriage and shipments: 5 ms;
* buying, prices and consumption: 5 ms;
* health events, levies, wages and rents: 3 ms;
* the day's share of weekly and monthly work: 6 ms;
* hazards, totals and metrics: 2 ms;
* unallotted: 2 ms.

The 512 MB of state is divided the same way: 160 MB for the place and its geometry, 64 MB for people, households and dwellings, 64 MB for establishments, stocks and shipments, 96 MB for the grids and terrain, 32 MB for travel tables and assignments, 48 MB for totals and metrics, 16 MB for holdings, actors and funds, 16 MB for the land of the rural units and its holders, 8 MB for the households and people of the rural units, and 8 MB unallotted.

### Measuring

The budgets are measured as soon as the simulation's kernel exists, before its content does. A generator produces [synthetic cities](specs/synthetic-city.md) with the ceiling's counts and with the supported maximum's. Every system in the day's list is present from the start. The parts most likely to dominate are written for real at once, against adversarial inputs: resolving competing claims, allotting carriage among shipments, creating and cancelling shipments, and rationing at markets. The rest are stand-ins that read and write the tables the real system will, in the same passes, with placeholder arithmetic. Each stand-in is then replaced under a budget that already exists.

The benchmark command steps each synthetic city through several years, including a famine, an epidemic, a fire and a burst of edits to the street graph. It measures, for each system:

* its time per day, average and worst, with the process pinned to one performance core, taking the least of several repetitions, which is steady even on a machine in use;
* the rows it touched per day, which is the same on any machine;
* peak committed memory.

It also measures the time to rebuild the travel tables, to validate the whole city, to write a snapshot, and to answer a command during fast-forward. Baselines are kept in the repository. A change fails if time on the reference machine or peak memory exceeds the baseline by more than a tenth, or if rows touched rise at all without the baseline being changed with it. Continuous integration, on other hardware, checks rows touched and memory.

### Protecting the machine

The server protects the machine even if the simulation misbehaves.

* Every process that runs the simulation, the server or a headless run, watches its own committed memory. At a soft limit of 1.5 GB it writes a snapshot, pauses and reports.
* Each such process runs inside a Windows job object with a commit limit of 2 GB. Past that, an allocation fails and the process stops, having saved at the soft limit. The render browser runs in a job of its own with its own limit, so it cannot take the server with it.
* The simulation uses one thread, at normal priority, which Windows will usually place on a performance core. Work beside the simulation is limited to two worker threads, except for [a rebuild of the travel tables that the clock is waiting for](specs/travel.md#work-on-other-threads).
* A snapshot is written as a stream, the run state a column at a time, so that needs little memory. The place, which does not change under the writer, is written by a worker, which holds the whole of its text, and the run state's share has a budget of 150 ms at the ceiling and 600 ms at the supported maximum. Headless runs write no autosaves unless asked.
* A headless run must be given an end: a date, a condition or a time limit.
* The machine runs at most two headless runs and one render at a time, across all processes, so several agents working in parallel cannot multiply the load. Each slot is a named Windows mutex, which is released if its holder dies, with a small file beside it saying which process holds it, for what and since when. A request that finds no slot fails at once with that information.
* Snapshots, autosaves and metrics on disk are kept to a set number and size.

## Modes

Builder and Scenario mode are the same simulation with different rules about commands. In Builder mode construction is free and immediate and anything can be placed anywhere, subject to validation. The simulation itself runs as it always does, and the townspeople still have to eat. In Scenario mode a command is checked against money, materials and labour, and construction takes time. A scenario is a city document, a ruleset, a goal and a set of starting conditions.

Filling in a city is a command to `tenure-gen`: subdivide these blocks into parcels, build on them, and give the buildings establishments and owners, using the ruleset's priors and a seed. It picks each lot's building type from priors keyed on the lot's location: the rank of its street, its frontage, its distance to a market or the centre, and whether it lies inside or outside the walls. Everything it makes is marked generated. It runs when asked, and during a run to place what holders build of their own accord, which is run state.

Before dividing land the generator honours [site reservations](specs/presentation.md#city-and-site-records). It fixes each building's floor datum, height to the highest roof surface excluding fittings, and any chosen storey count before assigning dwellings.

The queries (what is at a point, where a point lies along a street, the distance and walking time between two places), the labelled true-scale review sheet and the reader-facing map are commands in `tenure`, and they need neither the server nor the simulation. Validation of an edit is incremental, using a spatial index, so that checking one change to a city of 100,000 parcels does not recheck the city.
