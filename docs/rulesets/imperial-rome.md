# Imperial Rome: ruleset sketch

This is the untuned sketch of the Imperial Rome ruleset. It states what the ruleset has to express about food supply, labour, tenure and taxation, and about who laid out settlements and how they grew, in the simulation's terms, so that the set of mechanisms can be derived from it and from the High Medieval France sketch together (see "Rulesets" in the [design](../Design.md)). Its numbers are starting values with ranges and sources, not calibrated values. A number that is an estimate rather than a figure from a source says so, and says how it was made.

Ancient works are cited by author, short title and section (Frontinus, Aq. 78), inscriptions by their number in the Corpus Inscriptionum Latinarum (CIL), and modern works by author and year, listed under Sources. HS is the sestertius.

## Scope

### Period

The ruleset describes the early Empire in the early Flavian period, roughly AD 70–96, calibrated on Rome and Italy in AD 79, the year Vespasian died and Vesuvius buried Pompeii and Herculaneum. The reasons for that date:

* Pompeii and Herculaneum preserve the houses, shops, bakeries, water pipes, street fountains, painted notices and graffiti of two working towns as they were in AD 79. No other ancient town gives the reference town that much material evidence.
* The institutions the sketch has to place are mature and documented. The free grain dole runs under a prefect of the grain supply, fed by Egyptian and African grain through Ostia, Portus and Puteoli. Rome has nine aqueducts under a water commissioner with a permanent slave workforce. Indirect taxes are still partly farmed, while provincial direct taxes are collected under imperial procurators. Manumission and the status of freedmen follow the Augustan laws.
* Contemporary writers cover the subject: Pliny the Elder's Natural History (AD 77) and Columella on farming (the 60s). Frontinus wrote on the aqueducts around AD 97, close enough to use.

Later evidence is used only where nothing earlier exists, and is marked as later. That includes the Digest's legal texts and Diocletian's Price Edict of AD 301, which is used only for ratios, not prices.

### Places and scales

The ruleset's goods, economy and institutions apply across the early Empire, from Italy to the provinces: the Mediterranean coasts, Egypt, Spain, Gaul, Britain and the Rhine and Danube frontiers. Levies, tenure and military obligations are stated as general systems with parameters, and regional forms, such as Egypt's, are variants of them. The starting values are calibrated on Rome and Campania, whose institutions are the worked examples.

The kinds of city the ruleset covers, each with a worked example where the sources allow:

- a capital or great port city of hundreds of thousands, fed by sea and river from overseas as well as from its hinterland: Rome, with Alexandria, Antioch and Carthage on a smaller scale;
- a provincial capital or large city of tens of thousands, the seat of a governor or procurator, often a port or on a navigable river, as Lugdunum on the Rhône and Saône or Londinium on the Thames;
- a country town of a few thousand to a few tens of thousands, fed mostly from its own territory: Pompeii;
- a garrison settlement beside a legionary fortress or auxiliary fort, and a veterans' colony (see Military obligations);
- a village (vicus in the west, kome in the Greek east and Egypt) or rural market settlement of a few hundred to a few thousand people, in a town's territory or on an estate, without a council of its own (see Villages).

The two calibration places:

* The city of Rome, at a starting population of about 900,000 (range and sources under Demography), within the design's supported maximum, so it is a runnable example. Its figures below are stated for that population, with per-head rates that let a smaller city scale them. It is the example for a city's grain supply, water commission and fire service, which no other city had on Rome's scale.
* The reference town is Pompeii at its own size: about 66 ha inside the walls, of which about two-thirds is excavated, and 8,000–12,000 people. Estimates in that range are argued by Jongman (1988) and Wallace-Hadrill (1994); older estimates ran from about 6,000 to 30,000, and the starting value is 10,000. Pompeii supplies the town's plan, bakeries, shops, water system, elections, rents and the accounts of the banker Caecilius Iucundus. Herculaneum, a smaller neighbour with the same institutions, is used only where Pompeii is silent: its houses survive to their upper floors, with timber fittings, furniture and food carbonised in place (Wallace-Hadrill 2011).
* The hinterland: the land a city draws food from by road and river, with gateways to the outside world beyond it for what comes by sea or from further away. A country town's is its own territory; a great city's reaches overseas. For Rome: Latium, southern Etruria and the Tiber valley by road and river, with Egypt, Africa, Sicily and Sardinia beyond it, supplying grain through gateways from the outside world. For the reference town: a territory of a few hundred square kilometres of vineyards, olives and arable on the slopes of Vesuvius and the plain of the Sarno, and the sea.

Many buildings at Pompeii were still under repair in 79 after the earthquake of 62 or 63 (Tacitus, Ann. 15.22; Seneca, Nat. 6.1), so a scenario may start with buildings damaged.

### Villages

Most of the empire's people lived in the country, many of them in villages rather than on scattered farms. A village is a settlement below a town: its households are mostly smallholders, tenants and labourers who farm the land around it, with a few craftsmen and shops, a shrine, perhaps a periodic market, and sometimes a road station (mansio) of the state post or a cluster of dwellings around a villa estate. In the simulation a village is a place in a town's hinterland, or the whole of a Scenario-mode city, and its households are ordinary households.

* Size: a few hundred to a couple of thousand people in the west; Egyptian villages were often larger, Karanis in the Fayum perhaps a few thousand at its height (estimate).
* Government: a village has no council and is not a corporate actor in its own right. It belongs to a town's territory, and in Italy and the west it sits in a pagus, a rural district of that territory, whose officials (magistri pagi or vici) keep its shrines and festivals and are appointed by or answer to the town. Pompeii's territory had the pagus Augustus Felix Suburbanus, with a magister and attendants (Mau 1899). On an estate, the estate's owner or its procurator acts for the village. In Egypt, the example where the sources are fullest, each village has a village scribe (komogrammateus) and elders under the district's governor (strategos); census returns were made to the village scribe among others (Bagnall and Frier 1994).
* Taxes: the town, or in Egypt the district, assesses and answers for the village's levies, and village officials collect them (see Direct taxes in the provinces). In Egypt the village has the state granary into which tax grain is paid before it is shipped.
* Markets: a village's market, where it has one, is held at an interval with an offset from its town's and its neighbours' (see Calendar). Larger purchases are made at the town.
* Dwellings: farmhouses and village houses, with yards, stores and animal pens, owned or held with the land; few let rooms, and no apartment blocks (see Dwelling types).
* Classes: smallholders and tenants and labourers make up most of a village's households, with a few shopkeepers and craftsmen; notables live in the town or on their estates, not in the village (estimate).
* Worked examples: an Egyptian village such as Karanis or Tebtunis, from its papyri and excavated houses; a village in a pagus in Italy; a roadside vicus with a road station in Gaul or Britain.

### Calendar

The ruleset's dates are in the modern (Gregorian) calendar, with the seven-day week and 24 equal hours. Sources give dates in the Julian calendar, which in the first century runs two days ahead of the proleptic Gregorian: 17 December Julian is 15 December Gregorian. The dates below are converted.

* Daylight is a function of latitude and date. At Rome (42° N) it is about 9 hours at the winter solstice and 15 at the summer solstice; at Alexandria (31° N) about 10 and 14; on Britain's northern frontier (55° N) about 7 and 17½ (computed).
* Markets are held at an interval of days that is a parameter of each market, with an offset so that neighbouring towns' markets fall on different days. In Italy the interval is eight days (the nundinae), and graffiti at Pompeii list the market days of Pompeii, Nuceria, Nola, Puteoli, Capua, Rome and other towns (Laurence 2007). A large city also has daily markets.
* Festival days stop work or bring public spending. Each city has its own festivals, with games paid for by its magistrates and benefactors. Not everyone stopped work on games days. Starting value: a games day removes a third of urban labour (estimate). At Rome, the example, the regular games filled about sixty days (Scullard 1981): the Ludi Megalenses (2–8 April), Cereales (10–17 April), Florales (26 April–1 May), Apollinares (4–11 July), Romani (2–17 September) and Plebeii (2–15 November), plus those emperors added; Titus dedicated the Colosseum in AD 80 with games (Suetonius, Tit. 7.3) that ran for a hundred days (Dio 66.25.4), an exceptional inaugural programme rather than part of the ordinary calendar. The Saturnalia (from 15 December) and the Compitalia (early January, on a day set each year) also matter. Towns have fewer games.
* The agricultural year in the Mediterranean (Columella 11; Pliny, Nat. 18): wheat sown October to December and harvested in June and early July; vintage in September and October; olives November to February. Grain is cheapest in July and August. North of the Alps the harvest is later, in August (estimate), and spring-sown crops are more common. In Egypt the crops are sown as the Nile flood recedes, in October and November, and harvested in March to May, so Egypt's grain is on the market before Italy's harvest.
* Sailing: Vegetius (4.39, a late source) gives 25 May to 12 September as safe and 9 November to 8 March as closed. The Alexandrian grain fleet reached Italy in spring and summer (Seneca, Ep. 77.1).

For reading sources: the Roman year has the Roman months, each counted back from three fixed days, the kalends (the 1st), the nones (the 5th or 7th) and the ides (the 13th or 15th). The nundinae are an eight-day market cycle. The day and the night are each divided into twelve hours, so an hour of daylight at Rome is about 45 minutes at the winter solstice and 75 at the summer solstice.

### Money

* The Augustan denominations, as units of account: aureus = 25 denarii; denarius = 4 sestertii; sestertius = 2 dupondii = 4 asses; as = 2 semisses = 4 quadrantes.
* Accounts are kept in sesterces (HS).
* The base unit is one hundredth of an as: 1 as is 100 units, 1 HS 400, 1 denarius 1,600, 1 aureus 40,000. Prices are stated more finely, in fixed point.
* The simulation does not model coins; all money is a count of the base unit. For reading sources: each of these units was struck as a coin, and Nero's reform of AD 64 lowered the weight of gold and silver coins, not their values in account. The quadrans, the smallest coin struck in the first century, is the price of a public bath (Juvenal 6.447; Seneca, Ep. 86.9).

### Units of measure

The ruleset stores and states every quantity in SI units. The Roman measures below are for converting figures in sources, and the conversions in this sketch use these values.

* Length: foot (pes), 0.296 m; mile (mille passus), 1,480 m.
* Area: iugerum, 0.252 ha.
* Dry volume: modius of 16 sextarii, about 8.7 L at the sextarius below. A modius of wheat weighs about 6.5–6.8 kg (Rickman 1980; Foxhall and Forbes 1982).
* Liquid volume: sextarius, about 0.546 L; amphora, 48 sextarii or about 26.2 L; culleus, 20 amphorae or about 525 L.
* Weight: libra, about 327 g. Pompeii's table of standard measures in the forum was converted to Roman units by its magistrates (CIL X 793).
* Water flow: the quinaria, about 40 m³ a day (see Water and public works).

## Goods

The simulation tracks a good only if a household, an establishment or a levy treats it differently from the goods around it. The goods are those of a city anywhere in the early Empire; a good that matters only in some regions says which. Each good has the unit the ruleset stores it in, and the Roman measures sources use are under Units of measure. Everything else is folded into the household's ladder of wants as money spent.

Grain and bread:

- wheat (kg; sources measure it by the modius), including the hulled wheats, emmer and spelt, which were the bread grains of much of Gaul, Britain and the Danube lands;
- barley and millet, the coarse grains, as one good (kg): fodder for horses and mules, food for the poor and for bad years, and the grain that beer is brewed from;
- dried legumes, beans, lentils, chickpeas and peas (kg), eaten in place of grain when grain is dear;
- flour (kg), the product of the mill;
- bread (kg), the product of the bakery or of the household's own oven.

Other food:

- olive oil (L; sources measure it by the sextarius and the amphora), for food, lamps and the baths. It grows around the Mediterranean and is carried north to Gaul, Britain and the frontier armies, much of it from Baetica in southern Spain (Peacock and Williams 1986).
- wine (L, measured as oil), including the sour wine and vinegar that soldiers drank mixed with water;
- beer (L), the everyday drink of Gaul, Spain, Britain, the Rhine and Danube frontiers and Egypt (Pliny, Nat. 14.149). Writing tablets from the fort at Vindolanda, on Britain's northern frontier, record its supply to the garrison at the end of the first century (Bowman 1994).
- fish sauce, garum and liquamen (L), a condiment made on the Mediterranean and Atlantic coasts, with large works in southern Spain and North Africa (Curtis 1991);
- salt fish (kg), from the same works, which keeps and travels where fresh fish does not;
- fresh fish (kg, perishable), on coasts, lakes and rivers;
- salt (kg), for preserving fish, meat and cheese and for the table, from coastal salt pans and inland brine springs and mines;
- fresh meat, beef, mutton, goat, pork and poultry, as one good (kg, perishable);
- cured pork, bacon, ham and sausage (kg), a soldier's ration and a trade from Gaul to Rome and Italy (Strabo 4.4.3);
- cheese (kg), which keeps and travels, a soldier's ration and a trade good;
- milk and eggs, as one good (kg, perishable), sold near where they are produced;
- animal fat, lard, butter and tallow, as one good (kg), the fat for cooking and lamps in Gaul, Britain and the frontiers, where olive oil is dear. Pliny calls butter the food of barbarians (Nat. 28.133).
- vegetables and fresh fruit (kg, perishable);
- dried fruit and nuts, figs, dates, raisins and walnuts (kg), which keep and travel; dates are a staple in Egypt, Syria and the oases of Africa;
- honey (kg), the only sweetener, and a preservative and medicine (Columella 9);
- pepper and spices (kg), imported from India and Arabia through Egypt's Red Sea ports. Pliny puts what India, China and Arabia take from the empire at 100 million HS a year (Nat. 12.84).

Fodder:

- hay and straw (kg), fodder for draught and pack animals and cavalry horses, bedding, and thatch for roofs in the north.

Fuel:

- firewood (kg);
- charcoal (kg), the fuel of smiths, smelters and glassmakers and of braziers.

Water:

- delivered flow (m³ a day), the capacity of an aqueduct or spring at a distribution tank, a fountain or a private connection. It is a rate, never a stock: each day it is allotted among the uses it serves, and what is not drawn runs to waste.
- carried water (L), water a household has drawn from a fountain, well or river and holds. A household's daily draw is counted once, as a transfer from the source's flow, or from a cistern's stock, to the household.

A cistern holds a stock of water in litres, filled by rain on its roof and drawn down by its users, unlike a fountain, which holds none.

Building materials:

- building stone (m³), quarried locally almost everywhere;
- marble and decorative stone (m³), from Luna in Italy, Greece, Asia Minor and Egypt, many of the quarries imperial property, carried by sea for public buildings and rich houses;
- lime (kg), burnt from limestone, for mortar and plaster;
- sand (kg);
- pozzolana (kg), the volcanic ash of the Bay of Naples and the country around Rome, which makes mortar that sets under water (Vitruvius 2.6.1). It was shipped for harbour works elsewhere, as at Caesarea in Judaea (Brandon et al. 2014); where it is not available, crushed tile is used in its place.
- fired brick (piece), for walls, arches and the floors and flues of heated baths, used mostly in Italy and the west; walls in many provinces are of stone, timber or mud brick;
- roof tile (piece), the flat and curved tiles (tegulae and imbrices) used on roofs from Britain to Syria;
- mud brick (piece), sun-dried, the main walling of Egypt and much of the east;
- timber (m³), for framing, roofs, scaffolding and ships;
- lead pipe and sheet (kg), the plumber's product, for water networks, baths and roofs.

Metals and metal goods:

- iron (kg), in blooms and bars, smelted in Noricum, Gaul, Britain, Spain and many other places;
- copper (kg), from Spain, Cyprus and elsewhere;
- tin (kg), from north-west Spain and Cornwall, alloyed with copper to make bronze;
- lead (kg), from Spain and Britain, cast in stamped pigs;
- silver (kg) and gold (kg), as two goods, mainly from Spain (Pliny, Nat. 33.66–78, 33.95–97). Since the simulation does not model coins, the state takes them as bullion or smiths work them into silver plate and gold jewellery (see Luxuries).
- iron tools and fittings (kg), from knives and ploughshares to locks and hinges;
- nails (kg), used in great numbers by builders, carpenters and shipwrights. About 875,000 were buried when the legionary fortress at Inchtuthil in Scotland was abandoned in the late 80s (Pitts and St Joseph 1985).
- arms and armour (kg), made and repaired in the army's own workshops and bought from smiths, almost all for the army;
- bronze ware (kg): vessels, lamps, fittings and statues.

Ore is not a good. Metal was smelted at or near the mine, so a mine is an establishment whose product is metal.

Cloth and leather:

- wool (kg), washed;
- flax and hemp (kg), flax for linen, and hemp, with esparto grass in Spain, for rope;
- woollen cloth from the loom (kg), unfinished;
- woollen cloth and clothing (kg), finished by a fuller, who also cleans worn clothes. Tunics and cloaks were woven to shape, so cloth and clothing are one good.
- linen cloth and clothing (kg), the main cloth of Egypt, also woven in Gaul and Spain (Pliny, Nat. 19.7–10), and the cloth of sails;
- dyestuffs and pigments (kg): madder, woad, kermes and other dyes for cloth, and ochres and other pigments for wall painting;
- alum (kg), the mordant that fixes dyes, also used in tanning, from Egypt, the Aegean and the Lipari islands (Pliny, Nat. 35.183–190);
- urine (L), collected from latrines and households for fullers and tanners, and taxed (see Taxation and transfers);
- purple-dyed wool and cloth (kg), dyed from murex shellfish at works on the coasts of Phoenicia, the Peloponnese and North Africa (Pliny, Nat. 9.124–141), and worn as the mark of rank and wealth, from the stripes on a senator's tunic to whole garments;
- silk (kg), woven or as thread, imported from China through India, with the wild silk of Cos (Pliny, Nat. 11.76–77). Unlike purple, which the empire's dye works make from wool, most silk reaches a city from the outside world, at a price set there.
- hides (piece), from butchers and herds. Strabo lists hides among Britain's exports (4.5.2), and the Frisii paid their tribute in ox hides for the army (Tacitus, Ann. 4.72).
- leather (kg), the tanner's product, for shoes, harness and the army's tents and shield covers;
- shoes (pair).

Containers and other wares:

- amphorae (piece), the jars in which oil, wine, fish sauce and dried fruit travel by sea, made beside the estates and works that fill them;
- barrels (piece), in which wine is kept and carried in the Alpine regions (Pliny, Nat. 14.132), Gaul and along the Rhine;
- coarse pottery and lamps (piece), made locally almost everywhere;
- fine tableware (piece), the red-gloss terra sigillata made in large workshops at Arezzo and, in this period, La Graufesenque in southern Gaul, and carried across the western provinces (Peacock 1982);
- raw glass (kg), made from the sands of the Syrian coast and Egypt (Pliny, Nat. 36.190–194) and shipped in lumps;
- glassware and window glass (kg), blown or cast from raw glass in towns across the empire;
- rope (kg), for ships, cranes, wells and carts;
- pitch and resin (kg), for caulking ships and lining amphorae and casks for wine (Pliny, Nat. 16.52–61);
- papyrus (roll), made only in Egypt and used across the empire for letters, accounts and records (Pliny, Nat. 13.68–89). Wooden writing tablets, plain or waxed, are made where they are used from local timber and are not tracked.

Luxuries:

- perfume, unguents and incense, as one good (kg), from the aromatics of Arabia and the east and from local oils and flowers, used by households, at funerals and in temples;
- silver plate (kg), tableware and display vessels worked by silversmiths from silver bullion, held by rich households as both display and a store of wealth;
- gold jewellery (kg), worked by goldsmiths from gold bullion, often set with stones and pearls;
- pearls, precious stones and amber, as one good (kg), set in jewellery or worn as they are. Pearls and most gems come from the Red Sea, the Gulf and India through Egypt, and amber from the Baltic by the overland route to Aquileia. Pliny describes the trade and its prices (Nat. 9.106–123 for pearls; 37 for stones and amber).
- ivory and tortoiseshell, as one good (kg), from Africa and India, carved or used as inlay and veneer on furniture;
- citrus wood (m³), the figured wood of the North African thuya, cut in Mauretania, used for table tops and veneer. Pliny reports single tables costing hundreds of thousands of sesterces (Nat. 13.91–102). Its price and use set it apart from ordinary timber.
- fine furniture (kg), couches, tables and chests veneered or inlaid with citrus wood, ivory, tortoiseshell and bronze, made by cabinetmakers in the larger cities;
- fine glassware (kg), cameo, cut, gilded and coloured glass, made by specialist workshops from raw glass and sold at many times the price of ordinary glassware.

No residual luxury good is needed: anything costly that none of these goods covers, such as statues or paintings, is folded into the household's ladder of wants as money spent.

Livestock:

- cattle (head), for draught, ploughing, meat, milk and hides, raised in large herds in Gaul, Britain and the Danube lands;
- horses (head), for cavalry, the state's post and the rich;
- mules and donkeys (head), for pack, carts and mills;
- camels (head), for pack in Egypt, Syria and Africa;
- sheep and goats (head);
- pigs (head).

The army is supplied with the same goods as everyone else, chiefly grain, cured pork, cheese, sour wine or beer, salt, fodder, leather and arms. Olives and grapes are pressed where they are grown, so a farm's product is oil and wine. Soap is not a good: Pliny describes it as a Gaulish pomade for reddening the hair, made from tallow and ash (Nat. 28.191), and people washed with oil and a strigil, and fullers with urine and fuller's earth.

Slaves are persons with a status, not goods (see Labour), but they are bought and sold and the sale is taxed, so the ruleset has to express a trade in persons.

## Food supply

### Yields and seed

* Seed: 100–135 kg/ha, from 4–5 modii of wheat a iugerum (Columella 2.9.1; Varro, Rust. 1.44.1). Starting value: 130 kg/ha.
* Yield: tenfold to fifteenfold in parts of Etruria (Varro, Rust. 1.44.1); eightfold to tenfold on the best Sicilian land (Cicero, Verr. 2.3.112); hardly fourfold over most of Italy (Columella 3.3.4). Starting value: 6 to 1, range 4 to 10; 8 to 1 on the best Campanian land, which was famously fertile (Pliny, Nat. 18.111).
* At 130 kg/ha sown and 6 to 1, the gross yield is about 0.8 t/ha in a sown year (30 modii a iugerum), 0.65 t/ha net of seed.
* Rotation: grain alternates with fallow or legumes (Columella 2.10). Starting value: half the arable under grain each year.
* Vines: at least one culleus of wine a iugerum, about 2,100 L/ha, and one vinedresser to 7 iugera, about 1.8 ha (Columella 3.3.8–10). The slopes of Vesuvius were largely vineyard, and Pompeian wine was exported.
* Land per head, derived from the above: with half the arable sown, a hectare of arable yields about 390 kg gross and 325 kg net of seed a year, so 0.62–0.77 ha of arable gives one person 200–250 kg of wheat a year after seed. That is before the farm's own people, its animals, losses, rent and taxes, which come out before any surplus reaches a town. The balance tier uses this.

### Variation from year to year

* From modern rainfall records, Garnsey estimates that wheat failed about one year in four in Attica and barley one in twenty (Garnsey 1988, ch. 1). Italy is wetter and failures there are rarer.
* Starting value: each rural unit's yield is its mean times a yearly factor with a coefficient of variation of 0.25 (range 0.15–0.35, an estimate from Garnsey's discussion), floored at 0.2.
* Correlation, all estimates: 0.8 between units within 50 km; 0.5 across central Italy; 0.2 between Italy and each province; 0.1 between Egypt, whose harvest depends on the Nile flood rather than rain, and anywhere else. That independence is why overseas grain insured Rome (Horden and Purcell 2000).
* Crises: in AD 51 Rome was said to have fifteen days' grain left (Tacitus, Ann. 12.43); in 62 a storm wrecked about 200 grain ships in harbour (Ann. 15.18).

### Storage and loss

* Losses, all estimates: 2% a year in a large granary, 5% in a household store, 10% where storage is poor.
* Large cities, ports and garrisons have warehouses and granaries (horrea), built and owned by the state, rich families and investors, and often let out in parts to merchants (Rickman 1971); a town has few or none, and merchants and households hold its stock. Parameters: capacity, owner, rent. Rome's, such as the Horrea Galbana, Agrippiana and Lolliana, and many at Ostia, are the example, and the emperor's granaries hold the dole's grain.
* Stockholders: shippers and merchants who sell on the market; the state's granaries; large landowners; and households, which keep a month or less in the city and a year on a farm.

### Carriage

Carriage is charged by weight and distance, in base units per tonne-kilometre for each mode, the same for every good. Customs, which are charged on value, are a separate levy (see Indirect taxes). The only full tariff, the Price Edict, is in the inflated money of AD 301, so its rates are calibrated once against the price of wheat and converted to first-century money.

* Sea, river and land carriage cost about 1 to 4.9 to between 28 and 56, from the Edict (Duncan-Jones 1982). ORBIS uses rates of the same kind, including the Edict's wagon rate of 20 denarii for 1,200 librae a mile, about 0.035 denarii a kilogram a kilometre (Scheidel 2014; Scheidel and Meeks 2012).
* Duncan-Jones calculates from the Edict that carrying wheat 100 Roman miles (148 km) by land cost about 55% of its value, against about 1.3% by sea (Duncan-Jones 1982). That is about 0.37% of the wheat's value per km by cart, and the sketch takes 0.07% per km upstream by river and 0.01% per km by sea (estimates within the Edict's ratios).
* Starting values, derived from those shares at the starting wheat price of 0.6 HS a kilogram (600 HS a tonne): cart 900 base units a tonne-km (about 2.2 HS); river upstream 170 (about 0.4 HS); river downstream 85, half the upstream rate (estimate); sea 24 (0.06 HS). The rates are fixed in money and do not move with the price of the goods carried.
* Speeds, all estimates: ox cart 15–20 km a day; pack mule 25–35 km; walker 30 km, as in ORBIS; a merchant ship under way 4–9 km an hour (2–5 knots), 90–220 km a day. Pliny records fast passages of seven to nine days from Sicily or Puteoli to Alexandria (Nat. 19.3); the return against the prevailing winds took a month or more (Casson 1971).
* Loads: a wagon of 390 kg (1,200 librae), from the Edict; a mule pack of 100–150 kg (estimate); a large grain ship tens of thousands of modii, from about 100 t to several hundred tonnes.
* Ports and rivers: a large city on the coast or a navigable river draws food in by sea and river as well as by road. Seagoing ships land at a seaport, and cargo goes on to the city by river barge or by coaster, with handling at each change. Parameters: each port's seasonal capacity, the river leg's length and time, and whether barges go upstream by towing or sail. Rome is the example: Puteoli received the Alexandrian fleet; Claudius began the harbour of Portus beside Ostia in AD 42 and Nero completed it; from there grain went up the Tiber about 35 km in towed barges (naves caudicariae), taking two to three days (estimate); and grain landed at Puteoli went on to Ostia by coaster. Lugdunum on the Rhône and Saône, and Alexandria by the Nile and its canals, work the same way.
* Carriage restrictions: a city may forbid a mode of carriage in some streets or at some hours. Rome, the example of a large city, barred wagons from its streets by day except for public building and demolition (Tabula Heracleensis; Crawford 1996), so by day carriage there is by porter and pack animal. In Pompeii, the example of a town, some streets were one-way or closed to carts (Poehler 2017).
* A country town's food comes mostly by cart from its own territory, within a day's haul, and by sea or river if it lies on one; the reference town's from within 15 km and by sea.

### Imports

* Goods from beyond the hinterland enter from the outside world through gateways, ports and river landings, each with a seasonal capacity. Grain paid as a levy in kind arrives as the state's own stock, with only carriage paid; private grain is sold at the ruleset's price. A city that holds a garrison or is a provincial capital may receive tax grain this way; most cities receive only private grain.
* Rome, the example of a city fed from overseas: Egypt paid part of its land tax in grain, shipped to Rome; a late source gives 20 million modii, about 130,000 t, a year under Augustus (Epitome de Caesaribus 1.6). A speaker in Josephus, in AD 66, says Africa fed Rome for eight months of the year and Egypt for four (BJ 2.383–386). Sicily and Sardinia also sent grain. Rome's gateways are Portus and Ostia, and Puteoli. Starting value for 900,000 people: 80,000–130,000 t of tax grain a year, at least the dole's 80,000 t, or 90–145 kg a head, against total consumption of 180,000 t at 200 kg a head; the rest is bought (estimate between the dole's need and the Epitome's figure).
* Claudius insured grain shippers against losses at sea and rewarded those who built ships for the trade with privileges of status (Suetonius, Claud. 18.2–19; see Labour).
* A country town is fed from its territory and its regional market, and exports its territory's surplus: the reference town is fed from its territory and the Campanian market, and exports wine.

### Consumption

* Grain provides 65–75% of calories (Foxhall and Forbes 1982; Garnsey 1988), and wheat gives about 3,300 kcal/kg.
* Energy needs as fractions of an adult man at heavy work (about 3,000 kcal a day), estimates following Foxhall and Forbes's use of FAO/WHO intakes: ages 0–4, 0.4; 5–9, 0.6; boys 10–14, 0.85; girls 10–14, 0.75; men, 1.0; women, 0.75; over 60, 0.8 of the adult value.
* At 70% of calories from wheat, an adult man eats about 0.65 kg of wheat a day. Averaged over a normal age structure, that is 180–220 kg a head a year (estimate). Estimates for the city of Rome run from about 200 to 250 kg (Garnsey 1988; Erdkamp 2005), and Rickman puts the city's total need in the order of 40 million modii, about 270,000 t, a year (Rickman 1980). Cato's ration of 4–4½ modii a month for field slaves, about 0.85–1.0 kg a day, is a check (Agr. 56).
* Other food, estimates within the ranges in Foxhall and Forbes (1982) and Garnsey (1999): olive oil about 20 L a head a year; wine 100–250 L for an adult man; legumes in place of wheat when wheat is dear.
* Bread: in towns most people buy bread from bakers who mill their own flour, while country households grind and bake at home. Parameter: the share of a city's households that buy bread (estimate: most in a large city or an Italian town, fewer in a small provincial town). Pompeii, the example, has about thirty bakeries for 10,000 people, about three for every 1,000, many with donkey mills (Jongman 1988). Bakers work at night: Martial complains that at Rome schoolmasters in the morning and bakers at night leave a poor man no peace (Epigrams 12.57).

### Prices

* The normal price of wheat at Rome is poorly attested. In AD 19 Tiberius fixed the price and paid dealers 2 HS a modius, about 0.3 HS a kilogram, in compensation (Tacitus, Ann. 2.87); after the fire of 64 Nero cut the price to 3 HS a modius, about 0.45 HS a kilogram, as an emergency measure (Ann. 15.39), which implies a normal price above that. Starting values: 0.6 HS a kilogram (4 HS a modius) at Rome after the harvest and 0.45 HS a kilogram (3 HS a modius) in a Campanian town (estimates). Elsewhere the starting price is the price in the nearest surplus region plus the carriage to the city at the rates above, so a great city fed from overseas is dearer than a country town in a grain-growing region (estimate).
* Pompeian graffiti give retail prices of small purchases. A bar advertises wine at one as, better wine at two, and Falernian at four (CIL IV 1679), for a measure the notice does not state, and households listed daily purchases of bread, cheese, oil and onions on their walls (for example CIL IV 5380). These set relative prices of retail goods, not prices per litre or kilogram.

### The city's grain supply

A city's corporate actor may take part in the grain market in three ways, each a parameter of the city:

* Price intervention. In a shortage, magistrates or benefactors buy grain and sell it below the market price, or the city fixes a price and compensates dealers (Garnsey 1988). This is the usual form across the empire. In Greek cities of the east, officials elected as grain buyers ran it from a grain fund (Garnsey 1988). Parameters: the price that triggers it, the quantity, the selling price, and who pays. Starting values: triggered when wheat is 50% above its normal price; sold at the normal price; paid by the magistrates or a benefactor (estimates).
* Public stockholding. The city or the state keeps grain in its own granaries and releases it by its own rule rather than the market's. Parameters: capacity, target stock, release rule.
* Dole. A fixed ration given at a fixed price, often zero, to the holders of places on a capped list. Only Rome had a free dole on a large scale in this period; Oxyrhynchus in Egypt had one for a few thousand citizens around AD 270, later evidence that smaller cities could do the same (P.Oxy. XL, Rea 1972). Parameters: ration, period, price, eligibility, number of places, vacancy rule, transferability.

The worked example is Rome's dole, the frumentatio:

* What: a monthly ration of about 33 kg of wheat (5 modii), free. That is more than a man eats, so a ration feeds about one and a half people (Garnsey 1988).
* Who: adult male Roman citizens resident in the city whose names are on the list, the plebs frumentaria, freedmen citizens included. Junian Latins, slaves, foreigners and women in their own right are not.
* How many: Augustus fixed the number at 200,000 (Dio 55.10.1); in 2 BC he reports a little more than 200,000 receiving grain (Res Gestae 15). Starting value: a cap of 200,000 places (estimate for the Flavian period).
* Places: recipients held a token (tessera) that entitled them to collect. Caesar filled vacancies left by death by lot (Suetonius, Iul. 41.3); later legal texts in the Digest show places bought and left by will (Rickman 1980). Starting rule: a place falls vacant when its holder dies or leaves the city, and the vacancies of each month are filled by lot from eligible applicants. Transfer by sale or bequest to an eligible successor is a variant for later periods, off in the Flavian example.
* Where and when: from Claudius onward, recipients collected in the Porticus Minucia on an assigned day of the month at an assigned doorway (Rickman 1980). In the simulation it is a distribution facility whose catchment is the whole city, with a monthly trip for each recipient household spread over the month.
* Administration, as three responsibilities: procurement and shipping, storage, and distribution. The praefectus annonae, an equestrian prefect, has charge of procurement, shipping and storage, with procurators under him, one of them at Ostia, and the emperor's slaves and freedmen as clerks and stewards. Corporations of shippers, grain measurers and bargemen work under contract or regulation. Distribution was run under Augustus by senatorial prefects for the giving of grain (praefecti frumenti dandi); how it was divided between them and the imperial administration under Claudius and the Flavians is uncertain (Rickman 1980). The example gives distribution its own office and leaves its reporting line as a parameter.
* Stock, derived: 200,000 × 400 kg (60 modii) a year is about 80,000 t. That is about 30% of Rickman's 270,000 t for the city, or 44% of the 180,000 t that the sketch's starting population of 900,000 eats at 200 kg a head; the worked budget uses the second, matched set. Per head of the whole population, that is about 220 places and 89 t of wheat a year for every 1,000 residents; a smaller city with a dole scales its places to its eligible population rather than copying Rome's rate.
* Source: Egyptian and African tax grain first, then bought grain. Tax grain is the state's own stock and costs only carriage and storage; cash is needed only to buy any shortfall.
* Value, derived: at 0.45–0.6 HS a kilogram (3–4 HS a modius), the ration's grain is worth 36–48 million HS a year. That is its imputed value, not a cash charge. The budget shows the stock required, its imputed value, the cash spent on bought grain, and carriage and storage, separately.
* Emperors also gave cash handouts (congiaria) to the same plebs on accession and at triumphs, of 240–400 HS a head (Res Gestae 15).
* A place on the list draws migrants and encourages owners to free slaves in the way that makes them citizens.

## Labour

### Statuses of person

* A citizen (civis Romanus) can own property, make a will and marry with legal effect, pays the inheritance tax, and can be on a dole list. The free population of Italy is citizen and pays no direct tax there. In the provinces citizens are a minority: colonists and veterans, their descendants, and local office-holders granted citizenship. They pay the provincial taxes on land outside Italy.
* A town may hold Latin rights, under which its magistrates become citizens on leaving office (Lex Irnitana ch. 21; González and Crawford 1986). Vespasian gave Latin rights to the towns of Spain (Pliny, Nat. 3.30).
* A freedman (libertus) freed formally under the Augustan conditions is a citizen. He owes his patron respect and often agreed days of work (operae), the patron may inherit part of his estate, and he cannot be a town councillor or magistrate. His freeborn children are full citizens.
* A Junian Latin is a slave freed informally, or freed under 30 without approved cause. Free but not a citizen, a Junian Latin cannot make a will (the patron takes the estate) and is not on the dole list. The status becomes citizenship by these routes (Gaius, Inst. 1.29–34):
  - marriage to a citizen, a Latin or a freedwoman of the same status before at least seven adult citizen witnesses, and a child who reaches its first birthday, proved before a magistrate (1.29);
  - six years in the vigiles (1.32b), later reduced to three;
  - building a ship that holds at least 10,000 modii of wheat, about 65–68 t, and carrying grain to Rome in it for six years (1.32c, Claudius);
  - building a house in Rome costing at least half of one's property, which must be at least 200,000 HS (1.33, Nero);
  - later, running a mill in Rome for three years, grinding at least 100 modii a day (1.34, Trajan).
* A slave (servus) is the property of a household, a corporate actor or the emperor. A slave owns nothing in law but may hold a fund (peculium) from the owner, which can run a shop and buy freedom. A slave's child belongs to the mother's owner.
* A foreigner (peregrinus) is free but not a citizen, and does not draw Rome's dole. Most free people in the provinces are peregrini, citizens of their own towns, and pay the poll tax where there is one. An auxiliary soldier becomes a citizen on discharge (see Military obligations).

A status sets: eligibility for a dole; whether the person can be sold; whether wages go to the person or the owner; liability to the inheritance tax; and access to office.

### Orders

The orders are legal standing too, and sit on top of status: each is entered by a census qualification in property, free birth or its equivalent, and a grant or an election, and each carries rights of dress, seating and office.

* Senatorial order: a census of 1–1.2 million HS (Dio 54.17.3 and Suetonius, Aug. 41.1 give the two figures), membership of the senate or descent from a senator, and the emperor's grant for a new man. About 600 senators, most of them living at Rome for part of the year.
* Equestrian order: a census of 400,000 HS and free birth (Pliny, Ep. 1.19, where Pliny gives a friend 300,000 HS to bring him up to it). Several thousand across the empire (estimate).
* Order of decurions: membership of a town's council, by election or co-optation, with a census set by the town; at Comum it was 100,000 HS (Pliny, Ep. 1.19). Freedmen are barred (see Statuses of person); their freeborn sons are not. A decurion who becomes an equestrian keeps his seat: Pliny wants his town to have his friend as an equestrian as well as a decurion (Ep. 1.19).

An order is lost when the census is lost or by disgrace. An equestrian councillor who falls below the equestrian census but still meets his town's remains a decurion (inferred from the two censuses). A household's order is that of its head.

### Classes

Class is social standing and is separate from status and order. It sets a household's dwelling, consumption, make-up and ladder of wants. The early Empire is the plainest case of precedence and wealth diverging. Precedence follows the orders and free birth: a senator of modest means ranks above any freedman, however rich. Wealth does not: a freedman trader could hold more property than most of his town's councillors and still be barred from the council, and Petronius's freedman Trimalchio, with 30 million HS on his epitaph (Sat. 71.12), is the satire of the type. So the ladder below puts rich freedmen and traders in a class of their own, below the notables in precedence but overlapping them in wealth.

The ladder covers city and country. Classes are listed from highest precedence. Incomes and wealth are typical ranges, not bounds, and they and the shares of households are estimates except where a source is given.

- Notables. Defined by an order and the landed property that qualifies for it: senators, equestrians and decurions, who own estates and town property and hold office or are eligible for it. Grades: imperial, senatorial, equestrian, decurion, set by the household's order, with the ruler's family in the imperial grade above all others. The ruler's household lives in the palace that the ruler, as a corporate actor, holds (see Corporate actors); members of the ruling family who keep their own house are notable households of the same grade. At Rome, the example, that is the Flavian emperor's family on the Palatine. A lesser case is a governor's household, which lives in the governor's residence while he holds office and keeps the grade of its order, senatorial or, for Egypt's prefect, equestrian; a client king's household is the notable household of its own kingdom. Wealth from 100,000 HS (a decurion in a small town) to tens of millions; income chiefly rent and the produce of estates, at about 5–6% of the land's value a year (estimate, from Columella's reckoning of land as an investment at 6%, 3.3.9). Dependants: slaves, 5–20 in a decurion's or equestrian's house and 50–400 in a senator's (see Households), freedmen who owe them operae, and clients who call on them. Dwelling: a whole domus in town, and a villa in the country. Where: on the main streets and quieter quarters of a town, on Rome's hills. Share of households: under 1% at Rome; 3–5% in a country town, where a council of about 100 is about 4% of 2,500 households.
- Rich traders and freedmen. Defined by large-scale trade, shipping, banking, contracting or manufacture, without an order: rich freedmen, often Augustales in a town, and freeborn traders who have not entered the council. Precedence below the notables, above everyone else. Wealth from about 100,000 HS to millions, overlapping the notables'. Dependants: 5–50 slaves, and freedmen who manage businesses for them. Dwelling: a domus, or the main floor of an insula at Rome. Where: near the forum, the port and the main streets. Share of households: 1–3% at Rome and in a country town. A freeborn household of this class enters the notables when it is elected to the council; a freedman's cannot, though his sons can.
- Shopkeepers and craftsmen. Defined by running or working in a shop or workshop (taberna), a bar, a bakery or a fullery, or by a skilled trade or profession: smiths, carpenters, potters, physicians, teachers, scribes. Grades: proprietor, and hired or dependent worker. Income: a skilled worker 1.5–2 times the unskilled wage, 4.5–8 HS a day; a proprietor more, from his takings (estimate). Wealth: from a shop's stock and tools to tens of thousands of HS. Dependants: 0–3 slaves, freedmen, apprentices, and the family, who work in the shop. Dwelling: a taberna with a mezzanine (pergula) on the street, or a cenaculum on an insula's lower or middle floors, or a whole house with its shop for one who has grown rich (estimate). Where: on street frontages, the main streets for the more prosperous, and in a village on its street or square. Share of households: 20–30% at Rome; 25–35% in a country town; 5–10% in a village (estimate).
- Smallholders and tenants. Defined by a holding of land: owner-cultivators, and tenants (coloni) for a money rent or a share. Grades: owner, tenant. Wealth: land of 2–10 ha at about 4,000 HS a hectare, 8,000–40,000 HS (see Rural property), with stock and tools; income largely in kind. Dependants: the family, 0–2 slaves, day labourers at harvest. Dwelling: a farmhouse in the country, a village house, or a house in town from which the household walks out to its fields. Where: the territory and its villages, and a town's outer streets. Share of households: very few at Rome; 20–30% in a country town (estimate, from the households that hold land in its territory); 60–80% in a village (estimate).
- Labourers. Defined by work by the day or the job without a shop or land: porters, dockers, builders' labourers, carters, and farm labourers hired at harvest and vintage. Income: 3–4 HS a day when hired (see Wages). Wealth: little beyond clothes and tools. Dependants: the family only. Dwelling: a room or a garret on an insula's upper floors, or a share of one. Where: upper floors and back lanes, and near the docks, markets and building sites; in the country, in villages and on estates. Share of households: 50–60% at Rome; 25–35% in a country town; 15–30% in a village (estimate).
- The destitute. Defined by the lack of an occupation or tenure: beggars and the long-term unemployed. Income: alms and occasional transfers. Dwelling: a bed in a lodging house, or none. Where: lodging houses near the gates, the porticoes and the tombs outside the walls. Share of households: 5–10% at Rome; 2–5% in a country town; a few in a village (estimate).

The shares of households by class in a country town are guesses. They depend on how much country it serves, what its people sell outside, and how many of them work the fields around it. A town of a few hundred people is nearer to a village, where most households farm.

How class is fixed: by occupation, tenure and wealth, re-evaluated yearly, except that the notables are gated by order, so by census, birth and grant or election as well. A household whose occupation, tenure or wealth changes moves class at the next evaluation and looks for a dwelling to match. Status cuts across class: a slave belongs to his owner's household and takes its class, and a slave who runs a business on a peculium and lives apart forms a household whose class is set by his own occupation and wealth. A freedman's class is set the same way as a freeborn man's, except that he cannot be a notable. Institutional households, such as garrisons and slave gangs, have no class; their keeper provides their dwelling and keep.

The ruleset gives the shares of households for a settlement as a whole and not for the places named under Where, so in a run a household looks for a home anywhere in it.

Bands of wealth. Each class falls in one of three bands, which the buildings built for its households have. The bands are judgements from the wealth given above, not from precedence:

- Rich: the notables and the rich traders, whose wealth overlaps, from about 100,000 HS to millions.
- Middling: the shopkeepers, with a shop's stock and tools up to tens of thousands of HS, and the smallholders, whose land alone is worth 8,000–40,000 HS, much the same.
- Poor: the labourers, with little beyond clothes and tools, and the destitute.

The actors that keep up buildings of their own are all rich. The emperor has the revenue of an empire. A town of 10,000 has 100,000–300,000 HS a year (see Municipal finance), at least as much each year as the whole wealth of the poorest notable. The Augustales are rich freedmen.

### Households

* Most free urban households are small and nuclear in residence (Saller and Shaw 1984). Mean household size in Roman Egypt's census returns is about 4–5, larger in villages than towns (Bagnall and Frier 1994). Starting value for households without a large slave staff, which are most households: mean 4.0, range 1–8, counting resident slaves. Rich households are larger (see below), and the mean across all classes, checked against the reference population, counts all resident dependants.
* Age at first marriage: women in their late teens, men in their late twenties (Saller 1987; Shaw 1987). Starting values: median 18 and 28.
* Resident slaves, starting values: none for most poor households; 1–3 for an artisan or shopkeeper; 5–20 for an equestrian; 50–400 for a senator (Tacitus reports 400 in Pedanius Secundus's town house in AD 61; Ann. 14.43). The largest houses at Pompeii suggest households of 10–30 (estimate).
* A slave who runs a business on a peculium and lives apart is a household of slave status whose owner is another household.

### Slaves and freedmen in the population

* Estimates of slaves in Italy under Augustus range from about 3 million in a population of about 7 million (Brunt 1971) to 1–2 million (Scheidel 2005a). Starting values, estimates: 25% slave at Rome (range 15–35%), 15–25% in the reference town, more on villa estates.
* Freedmen are numerous in towns; at Rome and Ostia they and their descendants are a large share of the names in inscriptions (Hopkins 1978). Starting value: 20–30% of a town's free adults are freedmen (estimate).
* Prices: an ordinary slave cost in the order of 1,000–2,500 HS in the first century (Scheidel 2005b); Columella prices a skilled vinedresser at 8,000 HS (3.3.8). Starting value: 1,500 HS for an ordinary adult.
* Supply: births to slave women, the trade from beyond the frontiers, abandoned children, and captives; Josephus says 97,000 were taken in the Jewish War of 66–70 (BJ 6.420). In the simulation, slaves come from the outside world through a market at a ruleset price, and are born to slave mothers.

### Occupations and establishments

Sizes are estimates, informed by Treggiari 1980, Joshel 1992, Jongman 1988 and the remains at Pompeii. Counts are given for every 1,000 residents, so they scale to any town; Pompeii, the example, gives about three bakeries, over ten bars and cookshops, and a few dozen shops and workshops for every 1,000 people (estimate from the excavated two-thirds, scaled to the whole: about thirty bakeries, well over a hundred bars and cookshops and several hundred shops and workshops for 10,000).

- bakery with mills and oven: 4–12 workers, many of them slaves;
- shop or workshop (taberna): 1–4, often a family, or a slave or freedman running the owner's shop;
- bar or cookshop: 2–5;
- fullery: 4–15;
- builders: gangs of 10–100 under a contractor;
- porters, dockers and grain measurers: day labour or a corporation;
- carter or muleteer: one person and a team;
- potter, smith, carpenter: 2–10;
- fishing boat: 2–6;
- bank: one banker, who is a man, since a later legal text calls banking a man's work and bars women from it (Dig. 2.13.12);
- clerks and attendants of public and imperial offices: a few to dozens per office;
- farms: slaves on villa estates, tenants and smallholders, and day labourers at harvest and vintage. Columella's vinedresser to 7 iugera (1.8 ha) and Cato's 13 people for an olive farm of 240 iugera (60 ha; Agr. 10) are the starting values.

The ruleset says how the heads of a class's households divide among occupations, whether or not they run a business. No source counts them, so the shares are worked out as follows, and are estimates:

* Shopkeepers are in proportion to businesses. The ruleset's ranges for every 1,000 people, of which only those of the bakeries and the bars rest on the counts above, come to 37 at their middle. Merchants, clerks, tax contractors and fish curers are guessed at half a business each, which makes 39.
* The class shares give the same 1,000 people about 67 households of shopkeepers in a country town, at 4.5 people to a household. The ruleset assumes that the other heads are hired or dependent workers, who divide among the trades as the businesses do. So bakers are about 8% of the shopkeepers, or about 5 heads for every 1,000 people, where there are about three bakeries. No source supports the assumption, and a trade with large workshops, such as fulling, may have had more of them.
* One gang of ten builders for every 1,000 people makes 15% of the labourers.
* The other labourers' trades, and those of the rich traders, are guesses. Soldiers, watchmen, water workers and grain measurers have no share, since they serve in units and offices. Nor have quarrymen, salt workers and woodcutters, who are taken to work away from the town.

### Hours, days and seasons

* Working hours are daylight hours less one: about 8 in winter and 14 in summer (estimate).
* The calendar says only on which days work stops or is reduced as a rule: festivals and games days (see Calendar). The number of days a person works is a result of the simulation: workers are matched to jobs weekly and work the days an establishment hires them, and an establishment that cannot cover its wages sheds labour, so underemployment shows up in the result rather than being assumed. As a check on that result, a fully employed urban wage-earner works about 250 days a year (estimate).
* Peasant and slave farm labour is seasonal and task-based, and is not counted in days a year. It follows the tasks of the farm year, heavy at harvest, vintage and olive picking and light in between, as in Columella's calendar of farm work (11.2), and the rural units are stepped monthly.
* Harvest and vintage draw labour from the towns to the land, in June and July and in September and October in the Mediterranean (see Calendar).
* Shipping and dock work fall off from November to March.

### Wages

* No first-century unskilled wage is directly attested in Italy. Scholars use 3–4 HS a day: Cicero's implied 12 asses (3 HS) in the late Republic (Rosc. com. 28) and the denarius a day of the labourers in the vineyard, set in first-century Judaea (Matthew 20:2) (Duncan-Jones 1982; Temin 2013). Starting values: 4 HS a day at Rome, 3 HS in the reference town (estimates). Elsewhere the unskilled wage is set so that it buys about the same weight of wheat a day as at Rome and in the reference town, about 6.7 kg, at the city's own wheat price (estimate).
* Skilled labour: 1.5–2 times the unskilled rate (estimate, from the ratio between crafts and farm labour in Diocletian's Edict, two centuries later).
* Soldiers' pay is under Military obligations.
* Wages are paid by the day or the job, in money. A hired slave's wage goes to the owner. A household's own slaves are fed and clothed, not paid; farm slaves get rations, a wage in kind.

### Terms of hire

Each occupation states its terms of hire. How many days a worker is paid for follows from hiring (see Hours, days and seasons).

- Household and farm slaves: owned, not hired; kept by the household with food, clothing and lodging. Farm slaves get monthly rations (Cato, Agr. 56).
- Hired slaves: by the day, the job or the year, with the wage paid to the owner.
- Day labourers, porters, dockers and builders' labourers: by the day, in money, without keep.
- Farm labour at harvest, vintage and olive picking: by the day, or by the task under a contract with a gang leader, as in Cato's model contracts for picking and pressing olives (Agr. 144–145).
- Skilled craftsmen: by the day or the job, in money; an apprentice by a contract of several years with keep and no wage, or a small one (estimate).
- Shop and business managers (institores): usually the owner's slave or freedman, running the business on a peculium or for a share of its takings, with keep where they live in.
- Public slaves: kept by the town, with an allowance (estimate).
- Soldiers: by the year, for a term of 20–25 years, with pay in instalments and food, clothing and equipment deducted from it (see Military obligations).

### Institutional households

* Garrisons: a legion, an auxiliary unit, or a city's own guard, each kept by the state (see Military obligations). At Rome, the example: 9 praetorian and 4 urban cohorts of 500–1,000 men each, 6,500–13,000 men, and 7 cohorts of vigiles, 3,500–7,000 men (see Water and public works) (estimates). For 900,000 people that is 7–14 soldiers and 4–8 vigiles for every 1,000 residents. The soldiers are a capital's garrison and do not scale to other cities; the vigiles are the rate for a city that has a fire service.
* Public and imperial slave gangs: a town's public slaves, 20–60 in a town of 10,000, or 2–6 for every 1,000 residents (estimate); at Rome the familia aquarum, 240 public and 460 imperial slaves, about 1.2 for every 1,000 m³ a day of water delivered (see Water and public works).
* The court: an institutional household kept by the ruler at the palace, made up of the slaves and freedmen of the ruler's household (at Rome the familia Caesaris) who serve the family and the palace, and the officials of the ruler's own secretariats, at Rome the a rationibus, ab epistulis and a libellis and their clerks. At Rome, the example, 1,000–2,000 people (estimate). The palace guard is not counted here: at Rome it is the praetorian cohorts, counted under garrisons.
* Staff of the state's offices outside the palace: the emperor's slaves and freedmen, who in a province staff the procurator's office and the imperial estates and mines, and at Rome the grain supply and the treasuries: 1,000–3,000 at Rome (estimate), not counting the court or the imperial water gang, which are counted above. With the court, 2,000–5,000, or 2–6 for every 1,000 residents. They scale with the offices a city holds, not with its population, so a provincial capital has a few dozen to a few hundred, and a governor's own staff and slaves a few dozen more (estimates).
* Priestly colleges and temple staff; at Rome, the Vestal Virgins.

### Manumission

* Manumission has three outcomes under the lex Aelia Sentia of AD 4 (Gaius, Inst. 1.17–20, 1.38–40). An owner under 20 can free a slave only for a cause a council approves; without one, the manumission fails and the slave stays a slave. A slave under 30 freed without an approved cause, or freed informally, becomes a Junian Latin. Otherwise formal manumission makes the slave a citizen.
* Manumission by will is limited by the number of slaves the owner has, wherever they live: up to half of 3–10, a third of 11–30, a quarter of 31–100, a fifth of 101–500, and never more than 100. An owner of one or two is not limited (lex Fufia Caninia, 2 BC; Gaius, Inst. 1.42–46). Manumission in life is not limited.
* A tax of 5% of the slave's value is paid on manumission (the vicesima libertatis).
* Rates, estimates: 3% a year of urban slaves aged 25–45 and 0.5% of rural slaves (Scheidel 1997 discusses plausible ranges).
* The freed person forms a household or stays as a dependant, and owes the patron 0–30 days of work a year (estimate).
* These rules bind citizen owners wherever they live. A peregrine owner frees a slave under the law of his own community, and the freed slave becomes free but not a Roman citizen.

## Tenure

### Urban property

The forms of urban tenure are general; the examples and starting values are from Rome and Campania.

* Owner-occupied: a house lived in by its owner's household, often with shops let along its front, or an artisan's workshop and dwelling.
* Let by a private landlord: most of a large city's housing and much of a town's. Owners let whole buildings to a head tenant who sublets, or let units through a manager, usually a slave or freedman. Parameters: the lease's start date, its term, and how often rent is paid. Starting values from Rome and Italy, where leases ran from 1 July (29 June in the modern calendar) and rent was paid half-yearly or yearly in arrears (Frier 1980): a one-year term for rooms and apartments, up to five years for whole properties (estimates). Pompeian notices show what was let: the Insula Arriana Polliana offered shops with mezzanines, upper-floor apartments and a house from 1 July (CIL IV 138); the estate of Julia Felix offered a bath, shops and apartments on a five-year lease (CIL IV 1136).
* Sub-letting: the head tenant pays the owner a fixed rent and collects from the occupants.
* Public property: temples, porticoes, markets, baths and granaries belonging to the town, a temple or the state. Shops on public land are let.
* Urban property is an investment for the rich: at Rome, senators, equestrians, rich freedmen and the emperor; in a town, its councillors and rich freedmen.
* Vacant sites: there is no standing rule by which unused property passes to another. An actor with the authority may decree one for a place and a time. Vespasian, finding Rome disfigured by earlier fires and collapsed buildings, let anyone take and build on vacant sites whose owners did not build on them (Suetonius, Vesp. 8.5). That decree is an event a Flavian scenario at Rome can start with.

### Dwelling types

The kinds of dwelling are general; their building forms vary by region, and the Italian forms are the worked examples. Each class seeks a kind of building and a share of it (see Classes): an insula may hold a rich trader's household on its main floor, craftsmen in its shops and lower apartments, and labourers in rooms above.

- Large house of one household and its slaves: in Italy the atrium house (domus), 300–1,000 m² of ground in a town, larger at Rome (Wallace-Hadrill 1994); elsewhere a courtyard or peristyle house of the same kind.
- Apartment in a multi-storey block: in Rome and Ostia the insula apartment (cenaculum), with lower floors larger and dearer and upper floors smaller, cheaper and more exposed to fire and collapse. Blocks of several storeys are a feature of large cities, and of Egypt's towns, whose houses of mud brick rose to three storeys or more; a country town has few.
- Strip house: a narrow building end-on to the street, with a shop or workshop in front and living space behind, the common town house of Britain, Gaul and the Rhineland, often timber-framed.
- Taberna: a one-room shop on the street, often with a mezzanine (pergula) where its keeper lives.
- Room or garret: one room let to a person or small household.
- Bed in a lodging house or inn: a share of a room let by the night or the week, near the gates and on the roads into the city.
- Flat over shops, reached by its own street stair, as at Herculaneum (Wallace-Hadrill 1994).
- Rural: villa estate, farmhouse, and tenants' and labourers' dwellings.
- Village house: a house of one household with a yard, stores and pens for animals, owned or held with its land, often of mud brick in Egypt and the east and of timber or stone in the west (see Villages).

### Rents

* Juvenal says a year's rent of a dark room in Rome would buy a house outright at Sora or Frusino (3.223–225). Caesar remitted a year's rent to tenants paying up to 2,000 HS a year in Rome and 500 HS elsewhere in Italy (Suetonius, Iul. 38). Those are ceilings for relief, not the rents of comparable dwellings, but they show that rents at Rome were understood to be several times those elsewhere.
* Starting values a year, estimates informed by those figures and Frier (1980). The quarter used for the reference town is an assumption to test for sensitivity, not a ratio the sources establish.
  - Rome, room or garret: 300–600 HS;
  - Rome, small upper-floor apartment: 600–1,500 HS;
  - Rome, taberna with pergula: 600–2,000 HS;
  - Rome, large lower-floor apartment: 2,000–10,000 HS;
  - Rome, domus: 10,000–40,000 HS or more;
  - reference town: a quarter of the Rome figure for the same kind of dwelling;
  - other cities: scaled between the two by population (estimate).
* A check on rents: a fully employed unskilled labourer at Rome, working about 250 days at 4 HS, would earn 1,000 HS a year, so a room at 400 HS takes 40% of that income. The annual figure is an assumption for the check, not what the simulation pays; a labourer who is hired on fewer days earns less and feels the rent more. The circuit has to show that strain.

### Rural property

Rural land is held in three general forms, with Egypt's public land as a regional variant. Each can be farmed directly or let, and a letting has a term and a rent in money or a share of the crop.

* Private land, farmed by its owner's household, by slaves under an overseer (vilicus) on a villa estate, or by tenants (coloni) for a money rent or a share. Columella prefers tenants for distant land (1.7). Starting values: a money rent of 5–8% of the land's price a year, or a share of a third to a half of the crop (estimates). In the provinces private land pays the land tax (see Direct taxes in the provinces).
* The town's public land, such as pasture and woodland, let for rent to the highest bidder (see Collection: farming and direct).
* Imperial estates, run by procurators and let to head lessees (conductores) or directly to tenants. Rules for the large estates of Africa, under the lex Manciana, survive in an inscription of AD 116–117 from Henchir Mettich, later evidence: tenants paid a third of their wheat, barley, wine and oil and owed a few days' work a year at ploughing, harvest and weeding. They are the starting values for share tenancy on imperial land.
* State land in Egypt, a regional variant: much of the arable was public land let to state farmers for a rent in grain, beside private land that paid a lower tax in grain, and estates confiscated into the emperor's hands. Rent and tax are both a levy in kind with a rate by kind of land.
* Many households in a small town hold land in its territory and walk out to work it, so the boundary between town and hinterland runs through households. The fields in the city plane serve this for the nearest land.
* Land price: Columella reckons 1,000 HS a iugerum, about 4,000 HS a hectare, for unimproved land fit for vines (3.3.8). Starting value: 4,000 HS a hectare for good arable (range 2,000–8,000, estimate).

## Taxation and transfers

Each levy is stated by who pays, on what base, at what rate, when, and who collects it. The levies below apply wherever their payers are; a city's set depends on whether it is in Italy or a province and on how many of its people are citizens.

### Direct taxes in the provinces

Provincial land and persons pay direct taxes to the state. Italy does not pay the land and poll taxes, and neither do colonies granted the same privilege (ius Italicum).

* Land tax (tributum soli): a yearly levy on provincial land, assessed by a provincial census, paid in money or in kind. Each province sets its own assessment base: area and kind of land, or a share of the crop. Parameters: base, rate by kind of land, money or kind, census interval. Starting value: a tenth of the crop's value (an independent estimate; Hopkins's argument that taxes as a whole took about a tenth of the empire's product, Hopkins 1980, bounds it but does not establish the rate of any one tax).
* Poll tax (tributum capitis): a yearly sum for each person in the liable population, assessed by the same census. Each province sets the liable population. Parameters: ages, sexes, rate, and exemptions by status. Regional schedules: in Egypt it fell on men aged 14 to 62, at a reduced rate for residents of the district capitals (Bagnall and Frier 1994); later evidence from Syria has men from 14 and women from 12 liable to 65 (Dig. 50.15.3). Starting value for a province with no schedule of its own: a sum equal to 5–10 days of an unskilled wage a year (estimate) on adult men, Roman citizens exempt.
* Egypt is the main variant: much of its land tax and the rent of its public land were paid in wheat, delivered to state granaries and shipped to Alexandria and on to Rome (see Imports). Both are a levy in kind.
* Collection: three roles, each a parameter of the province, are the assessing authority, the collector and the account the sum is remitted from. In a province of cities, as in the west and in Campania's terms, the city's council answers for the assessment of its territory, collects through its own officers or contractors, and pays the sum to the emperor's procurator. In Egypt, whose district capitals had no councils in this period, the district's governor (strategos) and scribes under the prefect assess, village officials collect, and grain goes into state granaries in the villages before it is shipped. In the simulation the collecting actor collects from households and rural units and remits the sum to the state in the outside world, in money or in grain. A shortfall is the collector's arrears.
* A personal levy outside this pattern: after AD 70 Vespasian required every Jew, wherever he lived, Italy included, to pay two drachmas a year to the Capitol at Rome in place of the former payment to the temple at Jerusalem (Josephus, BJ 7.218). It is a direct levy with its own eligibility, paid to the state; two drachmas are taken as two denarii, 3,200 base units.
* Rome and Italy are the other side of the same flow: provincial revenue reaches the state's actors at Rome from the outside world, in money and grain, at a rate the ruleset or scenario gives. Estimates of total imperial revenue in the later first century are in the order of 800–1,000 million HS a year (Hopkins 1980; Duncan-Jones 1994). Vespasian said the state needed 40,000 million HS to recover from the civil war (Suetonius, Vesp. 16.3), and raised taxes.
* Mines and imperial estates are run by procurators or let to contractors (see Rural property).

### Indirect taxes

These fall on transactions and on citizens anywhere in the empire.

* Customs (portoria): an ad valorem levy at a gateway, on goods crossing a provincial boundary or entering a port, farmed to companies. Parameters: rate, goods exempt, gateways. Starting value: 2.5%, as in Gaul and in Asia, whose customs law of AD 62 shows how such a contract was let and how goods were declared (Cottier et al. 2008); rates of 2–2.5% were usual. A variant is the quarter levied on goods from India and Arabia entering Egypt, attested in the second century (the Muziris papyrus, P.Vindob. G 40822).
* Sales tax on auctions in Italy: 1% (the centesima rerum venalium) under Augustus (Tacitus, Ann. 1.78), halved by Tiberius, and remitted by Caligula when it stood at 0.5% (Suetonius, Calig. 16.3). Whether it was levied again by AD 79 is not known, so it is off in the Flavian example, with a rate of 0.5–1% for a scenario that turns it on.
* Tax on slave sales: 4%, paid by the seller from AD 57 (Tacitus, Ann. 13.31).
* Manumission tax: 5% of the value of a slave freed by a citizen.
* Inheritance tax (vicesima hereditatium): 5% of inheritances and legacies left by citizens, created by Augustus in AD 6 for the military treasury. Close kin and small estates are exempt (Dio 55.25; Pliny, Pan. 37–40). Collected at death, in this period by contractors. It falls on citizens wherever they live, so its yield in a provincial city depends on its share of citizens.
* A levy on a facility's by-product: Vespasian taxed urine collected from public latrines, which fullers used (Suetonius, Vesp. 23.3). It tests whether the levy mechanism is general.
* Local dues: a town's market dues, tolls at its gates and bridges, and rents of its public property, which it collects or lets (see Municipal finance).
* Water: at Rome, the example, private grants are the emperor's gift and are not charged, and the treasury's water revenue is about 250,000 HS a year from ground rents near the aqueducts (Frontinus, Aq. 118). A town may charge for private connections (estimate).

### Collection: farming and direct

* Tax farming survives for indirect taxes. A company of contractors (societas publicanorum) or a single contractor (conductor) bids for the right to collect a tax for a term, pays the state an agreed sum, and keeps what it collects above that, less its costs. In AD 58 Nero answered complaints by having the rules of each tax published and the contractors' abuses limited (Tacitus, Ann. 13.50–51).
* Over the first and second centuries the state moved collection to its own procurators, the inheritance tax first. In AD 79 both forms exist.
* Starting values: a five-year term; a bid of 80–90% of expected collection, so a margin of 10–20% before costs (estimate; no ancient figure survives).
* The contractor keeps what it collects above its bid and bears any shortfall from its own capital; if that is exhausted, the shortfall becomes its debt to the actor that let the contract, secured on its sureties' property (estimate of the general rule). With direct collection, the collecting actor bears the shortfall itself.
* Towns let their revenues the same way. The banker Caecilius Iucundus of Pompeii leased the colony's public pasture and a fullery, as his receipts for payments to the town show (Andreau 1974). Starting value: a town lets its market dues, pastures and public buildings for terms of a few years.
* Works contracts are the same mechanism reversed: the actor pays the lowest bidder to build or maintain.

### The state's treasuries

The state is one corporate actor with several treasuries, each a fund with its own revenues and charges. At Rome, the example:

* The aerarium Saturni, the public treasury, under prefects appointed by the emperor since AD 56.
* The aerarium militare, paying soldiers' discharge bonuses from the inheritance tax, and from the auction tax where a scenario levies it.
* The fiscus, the emperor's treasury, run by his secretary a rationibus. It pays for the grain supply, the imperial water gang and the garrisons, and takes a growing share of provincial revenue.

In a province, the state is represented by the governor and the emperor's procurator, who collects its revenues and pays its garrisons.

Surplus and shortfall, starting rules (estimates): the state's account beyond the city is part of the outside world, which receives remittances and pays garrisons and grain whatever the city's balance. A treasury inside the simulation, as at Rome, holds a surplus, and a shortfall is met first by the fiscus and then from the outside world, recorded so that a report shows the city's dependence on it.

### Municipal finance

A town is a corporate actor with its own revenues and charges. In Italy and most provinces it has a council and elected magistrates; Egypt's district capitals, the main exception, have magistrates serving as liturgies but no council in this period. The general form, with Campania and the town charters of Spain as the examples:

* Revenue: rents of public land and buildings, leased dues, entry fees and fines. The town's budget is not recorded anywhere in detail. Starting value for a town of 10,000: 100,000–300,000 HS a year (estimate, scaled from the fees below and the number of offices filled each year; to be tuned).
* Charges: public slaves, upkeep of the water network and public buildings, the cults and games.
* Surplus and shortfall, starting rules (estimates): a surplus goes to the town's chest and then to new public works; a shortfall postpones works, then falls on the magistrates and benefactors as further obligatory spending, and only then becomes arrears on what the town owes the state. Relief grain bought in a shortage is charged to whoever the intervention names, usually the magistrates or a benefactor, not to the chest.
* Entry fees: a new magistrate, councillor or member of an order such as the Augustales pays a fee (summa honoraria) to the town. Starting value: 2,000–10,000 HS in a town of 10,000 (estimate, from the range of fees collected by Duncan-Jones 1982).
* Obligatory spending by officers: magistrates pay for games from their own money, with a public allowance. Urso's charter requires each of its chief magistrates to spend at least 2,000 HS of his own and allows him up to 2,000 HS of public money (Lex Ursonensis ch. 70; Crawford 1996). Parameters: office, minimum spent, public allowance, purpose. In the Greek east the same obligation takes the form of liturgies, offices such as the gymnasiarchy whose holder pays for the service; Egypt's district capitals, which have no councils in this period, fill their offices this way. These are variants of the same mechanism.
* Benefaction: buildings and games are often gifts beyond what office requires. At Pompeii, M. Tullius built the temple of Fortuna Augusta on his own land at his own cost, and the priestess Eumachia gave the largest building on the forum (Zanker 1998).
* Labour on the town's works: adult men owe up to five days a year and three days for each yoke of draught animals (Lex Ursonensis ch. 98, the charter of a colony of 44 BC; the Flavian municipal law, the Lex Irnitana, has a similar rule: González and Crawford 1986).
* Streets: owners along a street keep it in repair in front of their property, under the aediles (Tabula Heracleensis; Robinson 1992).
* Aqueducts are built by emperors, governors, towns or benefactors, and kept by whoever owns them. At Rome, the emperors build and repair them: Vespasian restored the Aqua Claudia in AD 71 and Titus the Aqua Marcia in 79, as inscriptions on the arches that carry them over Rome's gates record. Upkeep there is paid by the aerarium for the public gang and the fiscus for the imperial gang and materials (Frontinus, Aq. 118).

### Corporate actors and their offices

In general:

- The ruler: a corporate actor that holds the palace and the ruler's properties and estates, collects revenue, and keeps the court as an institutional household. It spends by its own rule, not a ladder of wants: the court's upkeep first, then the garrisons and offices it pays for, then building, games and gifts such as cash handouts, as far as its revenue goes. Parameters: the order and shares of those charges, and what it does with a surplus (a reserve) and a shortfall (cut building and gifts first). The ruler's family is a separate notable household of the imperial grade, living in the palace (see Classes).
- The state, with its treasuries; in a province, the governor, the procurator and the emperor's estates.
- The town (colonia or municipium, or a peregrine city with its own institutions), with its council, magistrates and public slaves. In the west a council of decurions has commonly about 100 members in Italy and fewer in a small town (63 at Irni in Spain), and pairs of chief magistrates, aediles and quaestors are elected yearly, as in the Flavian municipal law (González and Crawford 1986); eastern cities have their own councils and offices under other names.
- Villages are not corporate actors. The town acts for a village in its territory, with the pagus or village officials as offices of the town, or in Egypt of the district; the owner or procurator acts for a village on an estate (see Villages).
- Garrisons (see Military obligations).
- Collegia: associations of a trade, a neighbourhood or a cult. Under the Augustan law a collegium needs the senate's or the emperor's authorisation; burial clubs of the poor are allowed generally. Parameters: kinds allowed, and whether an unauthorised collegium can be dissolved. In AD 59 the senate dissolved Pompeii's illegal collegia after a riot in its amphitheatre (Tacitus, Ann. 14.17).
- Temples and priestly colleges.
- Companies of contractors.

At Rome, the example of a capital:

- The emperor as ruler, with the fiscus, the palace on the Palatine, his properties and estates, and the court; his family is a notable household of the imperial grade.
- The senate; the aerarium Saturni and its prefects.
- The praefectus annonae and his procurators: the grain supply.
- The praefectus vigilum: the vigiles. The praetorian prefects and the city prefect: the garrison and public order.
- The curator aquarum, a senator, with two assistants and the familia aquarum.
- Aediles and praetors, with reduced duties: streets, markets, games.
- The vici of the fourteen regions, 265 in AD 73 (Pliny, Nat. 3.66), each with magistri who keep the crossroads shrines.
- Collegia, among them corporations of shippers, bakers and grain measurers with standing in the grain supply.
- Temples, priestly colleges and the Vestal Virgins.
- Companies of contractors.

At the reference town, the example of a town:

- The town (colonia or municipium) with its council of decurions, commonly about 100.
- Two chief magistrates (duoviri) and two aediles, elected yearly; every fifth year the duoviri are quinquennales and take the census. Over 2,500 painted electoral notices survive at Pompeii, many put up by neighbours or by trades such as fullers and fruit sellers (Franklin 1980; Mouritsen 1988).
- The Augustales, an order of rich freedmen who paid to join and paid for the emperor's cult, games and buildings. Their meeting hall survives at Herculaneum.
- Public slaves, priests and priestesses, and collegia.

## Military obligations

The army of the early Empire is a standing, paid, long-service force. It touches a city through the recruits it takes, as a garrison, as a buyer, through requisitions, and through the veterans it settles. These are general systems; a frontier city feels all of them, a town in Italy few.

### Recruitment

* Most recruits volunteer; a compulsory levy (dilectus) is exceptional and resented. Tacitus records Thracian tribes rising in AD 26 rather than give their young men to the levy and serve in distant lands (Ann. 4.46), and the Batavians' revolt of 69 began with a harsh levy (Hist. 4.14).
* A recruit leaves his household for his unit, which is in the simulated city only if it is garrisoned there. Legionaries are citizens, recruited mostly in Italy and the citizen communities of the provinces; auxiliaries are peregrini, recruited in the provinces, often near the frontiers.
* Parameters: the share of men in the recruiting ages who enlist each year, by status; the ages; whether a compulsory levy is in force; the destination. Starting values: ages 18–25; 0.5% of men of those ages a year in a frontier province and 0.1% in Italy (estimates); no compulsory levy.

### Garrisons

* A unit is an institutional household kept by the state, with a strength, a base, pay and rations. A legion is about 5,000 citizen infantry; an auxiliary cohort or cavalry wing about 500 or 1,000 non-citizens (estimates of paper strength). A legionary fortress or an auxiliary fort draws a civilian settlement of traders, craftsmen and soldiers' families beside it, which is a town in the simulation's terms.
* Pay: a legionary is paid 900 HS a year in AD 79; Domitian raised it to 1,200 a few years later (Suetonius, Dom. 7.3). Auxiliaries are paid less, perhaps five-sixths of a legionary's pay (estimate; the ratio is disputed). Food, clothing, boots and fodder are deducted from pay, as the pay records of legionaries in Egypt in AD 81 show (P.Gen.Lat. 1). Pay is in money, in instalments through the year, so a garrison brings coin into its city from the outside world.
* Rome's garrison, the example of a city garrison: 9 praetorian and 4 urban cohorts and the 7 cohorts of vigiles (see Institutional households). Most cities have no garrison, and keep order with the magistrates' slaves and the neighbours.

### The army as a buyer

* A soldier's ration is about 0.9 kg of wheat a day. Polybius, writing of the Republican army in the second century BC, gives an infantryman two-thirds of an Attic medimnus a month (6.39.13): about 35 L, or 26–27 kg of wheat at the weights under Units of measure. A legion of 5,000 therefore needs 1,570–1,650 t a year, with barley and hay for its animals, and cured pork, cheese, salt, sour wine or beer, leather and arms (derived).
* It is supplied in three ways, each a parameter of the garrison: purchase on the market at the market price; compulsory purchase, delivered at a fixed price set by the governor; and tax grain delivered as a levy in kind. Agricola, governing Britain in the late 70s, is praised for ending abuses of compulsory purchase, such as forcing farmers to buy back grain to deliver it or to carry it to distant camps (Tacitus, Agr. 19). Starting values: a frontier garrison buys half its grain and receives half as tax grain; compulsory purchase pays 80% of the market price (estimates).

### Requisitions and billeting

* Soldiers and officials travelling on state business may requisition carts, draught animals and lodging from the towns on their road, free or at fixed rates. An edict of AD 14–15 from Sagalassos in Asia Minor sets how many carts and mules the town must provide, to whom, and at what price (Mitchell 1976). Soldiers may be billeted in private houses.
* Parameters: what may be taken, by whom, the rate paid, and the town's quota. Starting value: a town on a main road meets a requisition of a few carts and animals a week (estimate).
* Visits: a governor's tour of the assize towns of his province, where he hears cases, and the rarer journey of the ruler with his court and escort, are occasional events in the city they reach. For their length the visitors are an institutional household in the city: they raise the demand for food, fodder and lodging, and trigger requisition and compulsory purchase at the city's expense. Parameters: how often, how long, the size of the retinue, and the requisition quota and purchases. Starting values: a governor's assize once a year in an assize town, for one to three weeks, with a retinue of 100–300 including litigants who come for it; a ruler's journey once in many years, for days to weeks, with a retinue of several thousand (estimates).

### Veterans

* Legionaries serve 20 years, and in practice up to 25; auxiliaries 25 years, after which they and their children become citizens, as their bronze discharge certificates (diplomas) record.
* On discharge a legionary receives a bounty of 12,000 HS, set by Augustus and paid from the military treasury (Dio 55.23.1), or land in a veterans' colony. Flavian colonies include Lindum (Lincoln) in Britain.
* A veteran forms a citizen household with capital or land. A colony founded for veterans is a town whose first households are veterans with allotments.

## Water and public works

### Water supply

Every city draws on wells, cisterns and, where it has one, a river. Many cities and towns across the empire also have an aqueduct, built by an emperor, a governor, the town or a benefactor, as Nîmes and Lyon in Gaul do; others have none. A network has sources of seasonal capacity in m³ a day, distribution tanks, and uses served in an order of priority: public fountains and baths, then private connections. Parameters: sources and their capacity, the network's owner, the order of priority, whether private connections are granted and charged, the size of the staff that keeps it, and its losses. Rome is the worked example of a large network with a commissioner and a permanent staff; Pompeii the example of a town network.

### The aqueducts of Rome

* Nine aqueducts: Appia (312 BC), Anio Vetus (272 BC), Marcia (144 BC), Tepula (125 BC), Julia (33 BC), Virgo (19 BC), Alsietina (2 BC), and Claudia and Anio Novus, completed in AD 52 (Frontinus, Aq. 4–15).
* Flows in m³ a day at 40 m³ a quinaria (see below), from the official records and from Frontinus's own measurements at particular points (Aq. 65–73), with the quinariae after each:
  - Appia: 34,000 recorded, 73,000 measured (841 and 1,825 quinariae);
  - Anio Vetus: 62,000 and 176,000 (1,541 and 4,398);
  - Marcia: 86,000 and 188,000 (2,162 and 4,690);
  - Tepula: 16,000 and 18,000 (400 and 445), all of it taken from other aqueducts, since its own springs were cut off by the Julia: 190 quinariae from the Julia, 92 from the Marcia and 163 from the Anio Novus (Aq. 68);
  - Julia: 26,000 and 48,000 (649 and 1,206);
  - Virgo: 26,000 and 100,000 (652 and 2,504);
  - Alsietina: not recorded, 16,000 delivered (392);
  - Claudia: 114,000 and 184,000 (2,855 and 4,607);
  - Anio Novus: 131,000 and 190,000 (3,263 and 4,738).
* Frontinus's measurements are not independent intakes: some are taken below points where water passes from one conduit to another, as the Tepula's are. The records total 12,755 quinariae and the measured supply about 10,000 more (Aq. 64). Starting value: the network's intake is the sum of the measured figures less known transfers, about 24,400 quinariae or 970,000 m³ a day, an upper bound, since other transfers are not separated.
* Deliveries (Aq. 78): 14,018 quinariae, about 561,000 m³ a day, 4,063 quinariae (163,000 m³) outside the city and 9,955 (398,000 m³) inside it, through 247 distribution tanks (castella). Inside the city: the emperor's uses 68,000 m³ (1,707½); private grants 154,000 (3,847); public uses 176,000 (4,401), of which camps 11,000 (279), 95 public works such as baths 92,000 (2,301), 39 ornamental fountains 15,000 (386), and 591 street basins 53,000 (1,335).
* Per head, for the starting population of 900,000: about 440 L a day delivered inside the city, of which about 60 L a day reaches the street basins, with one basin to about 1,500 people. These rates are Rome's; a smaller city scales its sources to its own aqueducts, and its fountains to its people (see The reference town's water).
* The quinaria is a pipe section, not a flow, and its conversion depends on head and velocity. Estimates run from about 33 to 56 m³ a day; about 40 is commonly used (Hodge 1992; Blackman 1978). Starting value: 40 m³ a day a quinaria.
* The balance is built from intakes, transfers between conduits and deliveries, each in m³ a day. The recorded deliveries are what reaches users. The rest is loss, which Frontinus put down largely to fraud by the water-men and to landholders tapping the channels (Aq. 75–76), along with leakage. Starting value: half the loss can be recovered by the commissioner's staff, and half is leakage that cannot (estimate).
* Private grants are made by the emperor's letter to a named person, delivered through a bronze nozzle (calix) of stamped size, and lapse on the holder's death or the sale of the property (Aq. 99, 105–113). Tapping pipes and bribing the water-men was common (Aq. 114–115).
* The curator aquarum, created in 11 BC, has two assistants (Aq. 99–100). The familia aquarum is a public gang of about 240 slaves, inherited from Agrippa, and an imperial gang of 460 created by Claudius (Aq. 116): overseers, tank keepers, inspectors, pavers and plasterers, some at the tanks and some along the channels (Aq. 117). The 700 slaves are about 1.2 for every 1,000 m³ a day delivered, the rate for scaling a water gang to a smaller network (derived).
* Upkeep: the public gang is paid from the aerarium, the imperial gang and materials from the fiscus (Aq. 118). Starting value for total upkeep: 1% of construction cost a year, a hypothetical rate with no ancient support, applied to the cost of the work it maintains. Frontinus gives no cost for the Marcia alone: the 180 million HS granted to Marcius in 144 BC paid both for repairing the Appia and Anio Vetus and for building the Marcia (Aq. 7).
* Seasonal flow: 75–100% of capacity, lowest in late summer (estimate).

The ruleset therefore needs water distributed by priority, grants held by named households that lapse, and losses that the commissioner's staff reduces.

### The reference town's water

* Pompeii drew on the Augustan aqueduct of Campania from the springs at Serino, which served the towns of the Bay of Naples. At Pompeii a branch fed a distribution tank (castellum aquae) by the Vesuvius gate, at the town's highest point. Lead pipes ran from it under the streets to water towers that reduced the pressure, and from them to street fountains, baths and private houses (Hodge 1992). About a dozen towers survive.
* Pompeii has about 40 street fountains for its 8,000–12,000 people. Starting value: one fountain to every 200–300 people, none more than 80 m from a house (estimate from Pompeii's plan).
* Lead pipes to private houses were stamped with their owners' names; larger houses had piped water to fountains, gardens and baths.
* Houses also had cisterns fed from their roofs through the impluvium, and there were deep wells. A cistern's supply depends on roof area and rainfall, about 800–1,000 mm a year in the region, mostly in autumn and winter (modern climate data).
* At the eruption parts of Pompeii's pipes were under repair after the earthquake. A scenario can start with a reduced supply.
* The aqueduct was built by Augustus; the town owns and pays for its own network. Private connections are at the owner's expense with the town's permission (estimate, by analogy with Rome).

### Drains and streets

Drainage is a property of streets and districts that lowers contamination. A city may have covered sewers, open drains in the streets, or neither. Rome, the example of a large city, has the Cloaca Maxima and a network of sewers. At Pompeii, the example of a town, fountain overflow and waste water ran along the streets, which have raised pavements and stepping stones.

### Fire and the vigiles

A city's response to fire is either a fire service, an institutional household kept by the city or the state, or the magistrates' slaves, the collegia and the neighbours. Parameters: whether there is a service, its size for every 1,000 residents, and its equipment. Most cities have no service: Trajan refused Nicomedia a brigade of 150 men for fear it would become a political club (Pliny, Ep. 10.33–34, later evidence). Rome's vigiles are the worked example of a service:

* The vigiles, created by Augustus in AD 6 (Dio 55.26): seven cohorts, one for each pair of Rome's fourteen regions, with barracks and outposts. Cohorts were about 500 men at first and 1,000 later; when they reached 1,000 is uncertain. They were recruited mostly from freedmen, and Junian Latins among them became citizens after six years. They had pumps, buckets, axes and mats and patrolled at night. A later legal text has their prefect require tenants to keep water in their rooms (Dig. 1.15.3.4). Starting value: 3,500–7,000 men.
* Building rules after a great fire are the general form of fire prevention, set by whoever governs the city. At Rome, the example, after the fire of AD 64, Nero's rules for rebuilding set street widths, limited heights, required porticoes on street fronts and walls of fire-resisting stone, forbade shared walls, and required householders to keep fire-fighting equipment (Tacitus, Ann. 15.43).
* A town without a service, such as the reference town, relies on the magistrates' slaves, the collegia and the neighbours.

### Walls

In the interior of the empire town walls no longer matter for defence. They are features with no upkeep, often built against; Rome's Republican wall and Pompeii's walls are the examples. Forts and fortresses on the frontiers are kept up by the army (see Military obligations).

## Settlements and their growth

A town's plan and its rise in standing were the work of several actors, none of whom planned the whole. A founding commission laid out a new town once; after that the council, the magistrates, the emperor, benefactors and ordinary owners changed it piece by piece. This section names those actors, the stages a town passed through, and where their interests conflicted.

### The decision makers

* The founding commission. A colony was founded under a law or, under the emperors, by the emperor's order, which named its founders. In the Republic these were elected commissioners, usually three, as at Aquileia in 181 BC (Livy 40.34). The founders took a site and a territory, by conquest, confiscation from a defeated or disloyal community, or purchase: Augustus says he paid about 600 million HS to Italian towns for land he gave his veterans, and about 260 million for land in the provinces (RG 16). They brought the settlers, chose the first magistrates and council, and gave the colony its charter (see Municipal finance for Urso's). They gained patronage of the colony, which passed to their families; the settlers gained land, and the people already there lost it.
* The surveyors (agrimensores). Under the commission, surveyors laid out the town's streets and blocks and divided the territory into a grid of square units (centuriae), usually 20 by 20 actus, about 710 m a side, and recorded the allotments on a map (forma), of which a lasting copy was made in bronze (Dilke 1971; Campbell 2000). They set the module; they did not decide who got what.
* Allotment by lot and by rank. House plots in the town and fields in the territory were assigned by lot, in rounds that ordered first the land, then groups of ten settlers, then the men within each group (Hyginus, in Campbell 2000). The size of an allotment was set by rank. At Aquileia, a Latin colony of the Republic, foot soldiers received 50 iugera, centurions 100 and cavalrymen 140 (Livy 40.34); for veterans settled with their units, Hyginus says land was given in proportion to rank (in Campbell 2000). So a new colony starts with a regular grid and a few sizes of holding that follow the settlers' ranks.
* The council of decurions and the magistrates. After founding, the council decided what the town built, let and spent, within its charter and its revenues (see Municipal finance and Corporate actors). The aediles had charge of the grain supply, sacred buildings, streets, baths, the market, and weights and measures (Lex Irnitana ch. 19; González and Crawford 1986). The council controlled change to private building too: Urso's charter forbade demolishing a building in the town unless the owner gave security to rebuild it (Lex Ursonensis ch. 75), and the Flavian municipal law has a similar rule (Lex Irnitana ch. 62). Burial inside the town was forbidden (Lex Ursonensis ch. 73), so tombs line the roads outside the gates, as at Pompeii.
* The governor and the emperor. They granted standing, titles and fiscal privileges (see Stages of standing), approved new local dues, and settled disputes over land. Vespasian let Sabora in Baetica move from its hill to the plain and build its town under his name, kept the dues Augustus had granted it, and told it to apply to the proconsul for any new ones (CIL II 1423, AD 77). At Pompeii his tribune T. Suedius Clemens heard cases, measured, and returned to the town public land that private holders had occupied (CIL X 1018).
* Benefactor families. Most of a town's public buildings were paid for by its notables, through office (see Obligatory spending by officers) or as gifts beyond it (see Benefaction). A benefactor chose what to build and where, often on his own land, and gained honour, inscriptions, statues and votes; his family's money went out of its estate for good.
* Owners of great estates. On a private or imperial estate the owner or his procurator decided where tenants lived and what was built, and a village grew there without a council of its own (see Villages and Rural property).
* Ordinary owners. Without a planner, owners divided houses into shops and flats, joined neighbouring houses into one, and built out over the street and onto public land. Pompeii's blocks show houses split and joined, and shops and flats cut out of houses and added to them, over the town's history (Wallace-Hadrill 1994). Houses were built over Pompeii's western wall once it no longer mattered for defence, and the town spread along the roads outside its gates. The council and the aediles reclaimed public land only when someone with authority pressed it, as Suedius Clemens did.

Pompeii is a worked example of a colony laid over an existing town. It was a town of Samnite origin with its own regular blocks and public buildings, which became Roman after the Social War. In 80 BC Sulla settled veterans there as the Colonia Cornelia Veneria Pompeianorum, on land taken from the old inhabitants. The colonists did not lay a new grid; they took land and houses and the offices of the town. Two of the colony's early magistrates, C. Quinctius Valgus and M. Porcius, built the amphitheatre at their own cost "for the honour of the colony" and gave its seats to the colonists in perpetuity (CIL X 852), and they built the covered theatre (Zanker 1998). Twenty years later the old Pompeians and the colonists were still quarrelling over voting and rights of way, and the dispute went to the colony's patrons, among them P. Sulla (Cicero, Sull. 60–62).

### Stages of standing

By the Flavian period every town in Italy was a municipium or colony of Roman citizens, so the steps below apply mostly in the provinces. Each step is a grant by the emperor, usually on petition, and each changes the town's offices, the citizenship of its people or its taxes (Sherwin-White 1973).

- Village (vicus or kome): no council; part of a town's territory or an estate (see Villages).
- Peregrine town (civitas): a community of non-citizens with its own magistrates and council under its own laws, paying the provincial land and poll taxes. A later imperial letter, probably of Diocletian, grants Tymandus in Pisidia the standing of a city with a council of fifty decurions, and hopes for a larger one as its people and resources grow (later evidence).
- Municipium with Latin rights: Roman-style charter, offices and courts; magistrates and their families become Roman citizens on leaving office (Lex Irnitana ch. 21; see Statuses of person). Vespasian gave Latin rights to all of Spain (Pliny, Nat. 3.30); whether in 70–71 or at his censorship of 73–74 is disputed. The towns that took them up, such as Irni, Malaca and Salpensa, became municipia Flavia under the Flavian municipal law.
- Municipium of Roman citizens: all its free people are citizens; it still pays the provincial taxes.
- Colonia: by foundation with settlers, often veterans (see Veterans), or increasingly as an honorary title for an existing town without new settlers. Nero gave the old town of Puteoli the rights and name of a colony (Tacitus, Ann. 14.27). The title alone changed little: Hadrian, in a speech Gellius reports, wondered that old municipia such as Italica and Utica should ask to become colonies when they would lose their own laws by it (Gellius, NA 16.13, later evidence).
- Ius Italicum: a colony's land is treated as Italian soil and pays no land or poll tax. The Digest lists the colonies that held it (Dig. 50.15, later evidence). It was granted separately from the title: Vespasian made Caesarea in Palestine a colony without ius Italicum but remitted its poll tax (Dig. 50.15.8.7).

The monumental side ran beside the legal one. Towns competed in public buildings as much as in titles: a forum with a basilica and temples, baths, a theatre, an amphitheatre, an aqueduct (see Water supply). Duncan-Jones (1982) collects the recorded costs of such buildings in Italy and Africa. A town that over-reached was left with unfinished works: in Bithynia, a little after this period, Nicomedia spent over 3 million HS on an aqueduct it abandoned, and Nicaea over 10 million on a theatre whose foundations were sinking (Pliny, Ep. 10.37, 10.39, later evidence).

A town moved between stages by petition through its envoys and patrons, by imperial favour after loyalty in a civil war or a visit, by foundation, and by veteran settlement, which could add colonists to an existing town as at Capua and Nuceria in AD 57 (Tacitus, Ann. 13.31). It stalled when it lacked rich families to fill its council and pay for its works, and shrank when its trade or territory declined or its settlers left: veterans enrolled at Tarentum and Antium in AD 60 did not repopulate them, since most drifted back to the provinces where they had served (Tacitus, Ann. 14.27).

### Where the interests conflicted

* A town's standing and buildings were paid for by its notables, through entry fees, obligatory spending and benefaction (see Municipal finance). It could climb only as fast as it produced rich families willing to hold office, and when too few were willing, office became a burden laid on them rather than an honour sought (later evidence, from the second and third centuries).
* The same families gained most from a step up. Under Latin rights office made them Roman citizens, and citizenship opened the route into the equestrian and senatorial orders (see Orders). The rest of the town gained less: its own laws gave way to the charter, and ius Italicum, where it was won, lightened the taxes of landowners most.
* The emperor gained loyalty and a town's name or cult for each grant, and lost revenue for each fiscal privilege. Ius Italicum was much rarer than the title of colony, as the Digest's short lists of holders show (Dig. 50.15). A town's local dues were the same kind of question on a smaller scale: Vespasian confirmed Sabora's old dues but left new ones to the proconsul.
* Settlers and the people already there contested land, votes and office, as at Pompeii after 80 BC.
* Private owners and the town contested public land and street frontage. Encroachment was ordinary and reclamation occasional.
* Neighbouring towns competed for standing, buildings, games and territory. Rivalry between Pompeii and Nuceria ended in a riot at Pompeii's amphitheatre in AD 59 (Tacitus, Ann. 14.17), two years after Nuceria had been reinforced with veterans.

## Demography and health

* Population of Rome: about 1,000,000 is the common estimate (Hopkins 1978; Scheidel 2003); others argue for figures from about 450,000 upward (Storey 1997). 200,000 adult male recipients of the dole alone imply 600,000 or more. Starting value: 900,000.
* Mortality: life expectancy at birth of 20–30 years. Frier uses the Coale-Demeny Model West life table at level 3 for women, with life expectancy at birth of 25 (Frier 2000). In it about 30% of infants die in their first year and about half of those born die before 10. Starting values: level 3 for towns and the countryside, including the reference town; level 2 (about 22.5 years) for a great city such as Rome, since large pre-modern cities had higher mortality than their countryside (Scheidel 2003), though the size of the difference is disputed.
* Fertility: a total fertility rate of 5–6 is needed to sustain a population at that mortality, and fits the census returns of Roman Egypt (Bagnall and Frier 1994). Starting values: 5.5 for free women, 4.0 for slave women (estimate).
* Seasonal mortality is a monthly multiplier set by region. Deaths at Rome, the example, peaked from August to October at about half again the year's average, from dated epitaphs (Shaw 1996; Scheidel 2001), largely from malaria and gastro-intestinal disease; Scheidel compares it with Roman Egypt's own seasonal pattern. Starting values for a Mediterranean city: a multiplier of 1.5 from August to October and 0.8 in spring; north of the Alps the late-summer peak is lower (estimate).
* Malaria is a property of place and season: low ground near standing water and river flood plains. It was endemic in Rome, on the Tiber flood plain, and in the low-lying parts of Latium (Sallares 2002).
* Epidemics: Suetonius records 30,000 deaths at Rome in one autumn in AD 65 (Nero 39.1) and another plague under Titus in 80 (Tit. 8.3). Starting value: an epidemic in a given year with probability 0.05, raising mortality 10–30% for a season (estimate).
* Migration: a large city with high mortality grows only by migration and the import of slaves. Rome, the example, drew migrants from Italy and the provinces, and its net free migration was in the order of several thousand a year (Scheidel 2004; Morley 1996). Migration follows the gap in wages, entitlements such as the dole, and rural conditions, and is bounded by the population of the places migrants come from; it is not set to hold the population steady. The historical net inflow is a check on the result, not a target (starting rule, estimate).
* About 300 people who died in the boat sheds at Herculaneum are a sample of a neighbouring town's population on one day, studied for health, stature and diet (Capasso 2001). Pompeii's own victims, about 1,100 recovered, are less complete as a sample. Both check the reference town's age structure; neither is a life table.

## Numbers for plausibility and generation

These priors are by kind of city, with Pompeii as the example of a town and Rome of a great city.

* Density: Pompeii's 8,000–12,000 people on 66 ha is 120–180 a hectare (Jongman 1988; Wallace-Hadrill 1994). Rome's residential districts were denser, perhaps 300–700 a hectare depending on the total taken (Storey 1997). Starting values: 150 a hectare inside a town's walls, 400 in a great city's residential districts.
* Plots: an old centre is often irregular, and newer quarters and new foundations, such as colonies and provincial towns laid out by surveyors, are laid out in regular rectangular blocks; Pompeii has both. Starting value for a large house: frontage 8–15 m, depth 25–40 m (estimate from the atrium houses in the plans in Wallace-Hadrill 1994). Apartment blocks at Rome and Ostia cover 300–1,000 m² (estimate).
* Houses at Pompeii range from one-room shops to over 2,000 m²; most are 100–350 m², with a long tail of large ones (Wallace-Hadrill 1994).
* Street widths: no empire-wide minimum for urban streets is known. Pompeii's lanes are about 2.5–4 m and its main streets about 7–9 m with pavements; some streets were closed to carts by kerbs or posts (Poehler 2017). Starting values: lane 2.5–4 m, street 4–6 m, main street 6–10 m. For reading sources: the 8 feet (2.4 m), and 16 feet (4.7 m) at a bend, that the Twelve Tables give for a via (Dig. 8.3.8) is the width of a rural right of way, which an agreement could set otherwise.
* Shop frontage: 3–5 m (estimate from Pompeii).
* Heights: atrium houses of one or two storeys; flats over shops of two or three storeys, whose upper floors are mostly lost at Pompeii but survive at Herculaneum; Rome's insulae of three to six storeys, limited by Augustus to 70 feet, about 21 m (Strabo 5.3.7), and lowered again by Nero's rules (Tacitus, Ann. 15.43). Starting values: 1–3 storeys in a town (2 for most buildings), 3–5 in a great city; a city's maximum height is a building rule, 21 m at Rome.

## What the mechanisms must express

Candidate mechanisms implied by this sketch, for the mechanism set to reconcile with the other sketches, each with its parameters and a guess at whether other rulesets need it.

- Money of account: named units of account with their ratios, the unit accounts are kept in, and the base unit every sum is counted in. Parameters: units, ratios, unit of account, base unit. General.
- Festival days: dates in the modern calendar on which work stops or is reduced, or that bring public spending, set by each city. Parameters: dates, share of labour withdrawn, spending. General. There is no parameter for days worked a year: that is a result of hiring.
- Market interval: a market held every so many days, with an offset so that neighbouring markets fall on different days, or daily. Parameters: interval, offset. General.
- Daylight hours: working hours as a function of the date. Parameters: latitude or a monthly table. General.
- Status of person: statuses with flags for owning property, being owned, receiving wages, eligibility for entitlements, liability to levies and access to office; status at birth from the mother. General.
- Status transition: a change of status at a rate, under conditions (the parties' ages, a council's approval, the size of a household), with a levy and an obligation to the former owner; or earned by service, such as an auxiliary's discharge, six years in the vigiles, or holding office in a town with Latin rights. Parameters: from, to, rate, conditions, levy, obligation, qualifying service. General in form; the conditions are Roman.
- Order: a legal rank above status, entered by a census qualification, birth and a grant or election, lost with the census or by disgrace, and carrying rights of office, dress and seating. Parameters: census, birth rule, means of entry, rights. General (the medieval estates are its nearest counterpart).
- Class: social standing, separate from status and order, defined by occupations and tenures or the lack of them. Each class has a precedence kept separate from income and wealth, grades, typical dependants, a ladder of wants, the dwellings it seeks as a kind of building and a share of one, and where it tends to live. Parameters: those, and the rule that fixes class, here occupation, tenure and wealth re-evaluated yearly, gated by order for the highest class, whose top grade is the ruler's family. General.
- Ruler: a corporate actor that holds a palace and the ruler's properties, collects revenue, keeps a court as an institutional household, and spends by its own rule, with an order and shares of charges and rules for surplus and shortfall, while the ruler's family is a household of the highest class. Parameters: properties, revenues, the spending rule, the court's size. General (the French king).
- Terms of hire: each occupation hires by the day, the job or the year, with or without keep, with the wage paid to the worker or, for a hired slave, to the owner. General.
- Trade in persons: persons bought and sold at a price, supplied from the outside world, with a sale levy. Shared with any ruleset whose world has slaves, such as the medieval Mediterranean towns.
- Labour obligation: days of work a year owed to an actor or a patron, by person and by draught animal. General (the town's labour levy, freedmen's operae, the French corvée).
- Entitlement: a recurring transfer of a good from an actor's stock to the holders of places on a capped list, at a price that may be zero, through a distribution facility; places filled by lot and possibly sold or bequeathed. Parameters: good, quantity, period, price, eligibility, cap, vacancy rule, transferability. Possibly general; France's alms are the test.
- Occasional transfer: a gift of money, food or games to a population on an occasion. General.
- Public stockholder: an actor holding a good for an entitlement or a price policy, with its own release rule. General.
- Price intervention: an actor sells at a fixed price or pays dealers a subsidy in a crisis. Parameters: trigger, quantity, price or subsidy, who pays. General.
- Levy in kind: a share of a harvest owed to an actor, or a fixed quantity by kind of land. General (Egypt's grain tax and public-land rent; tithe and champart). Where the land lies outside the hinterland, as Egypt's does for Rome, the grain arrives as stock from the outside world.
- Direct levy: a yearly sum per person in a liable population, or per unit of land by kind, assessed by census, paid in money or kind, with exemptions by status (the provincial land and poll taxes, the Jewish tax). Parameters: base, liable population or kinds of land, rates, exemptions, assessing authority, collector, beneficiary. General (the taille).
- Remittance: an actor that collects a levy passes a set sum or share of it to another actor, such as a city's council or an Egyptian district's officials to the state in the outside world, and carries any shortfall as arrears. Parameters: payer, payee, sum or share, due date. General.
- Levy on transactions: a charge on sales of a kind of goods or on goods passing a place, paid by buyer or seller, on a base of value (customs, auction sales, slave sales, a facility's by-product) or of count (a toll per cart or load). Parameters: event, base, rate, payer, beneficiary, exemptions. General.
- Levy on succession: a charge due when property passes at death. Parameters: event (an estate or legacy passing, or an heir succeeding to a holding), base (the value of the estate or legacy, or a fixed customary sum), rate, beneficiary, exemptions. The Roman inheritance tax is a share of the value of estates and legacies, paid to the military treasury, with close kin and small estates exempt; a medieval relief is a customary sum paid to the lord. General.
- Entry fee for office or order. General.
- Concession: an actor lets the collection of a levy, or the use of a property, for a term to the highest bidder, who pays its bid and keeps what it collects. Parameters: object, term, bid rule, margin, risk. General (contractors; farmed tolls, mills and ovens in France).
- Direct collection: an actor collects a levy through its own officers at a cost in wages. General; with the concession, it lets a ruleset choose between farming and collecting.
- Works contract: an actor pays the lowest bidder to build or maintain a work for a term, with a required workforce. General.
- Institutional household: non-kin kept by an actor: a garrison, the vigiles, a slave gang, a priestly college. Parameters: size, statuses, keeper, pay, deductions from pay, rations, and how it is supplied (purchase, compulsory purchase, levy in kind). General.
- Recruitment: people of given ages and status leave their households for an institutional household, voluntarily at a rate or by a compulsory levy with a quota, to a destination inside or outside the city. Parameters: ages, status, rate, levy quota, destination, term. General (the French host and town contingents are temporary versions).
- Compulsory purchase: an actor buys a set quantity of a good from producers at a fixed price below the market's, delivered where it directs. Parameters: good, quantity, price as a share of the market price, place of delivery. General (the French king's prise).
- Requisition: an actor takes carriage, draught animals or lodging from households or a town, free or at a fixed rate, up to a quota. Parameters: what, by whom, rate, quota. General (the French droit de gîte).
- Visit: an actor's retinue stays in a city for a time, as an institutional household that raises demand and makes requisitions and compulsory purchases there (a governor's assize tour, a ruler's journey). Parameters: frequency, duration, retinue, quota, purchases. General (a king's or lord's progress).
- Discharge settlement: a person leaving an institutional household after a term receives money or land and forms a household, possibly in a new town founded for the purpose (see Foundation). Parameters: term, grant in money or land, status granted. Specific to the Roman ruleset so far.
- Foundation: an actor founds a town, or adds settlers to an existing one, by laying out a grid of streets and blocks and a divided territory, and allotting house plots and fields by lot in sizes set by the settlers' rank. Land comes from confiscation, purchase or the actor's own; the people already there may lose land and be admitted to the new town or kept apart. The founders choose the first council and magistrates and become the town's patrons. Parameters: founding actor, settlers (number, status, ranks), grid module, allotment sizes by rank, source of land, treatment of the existing population, charter. Possibly general (a French new town is the test).
- Grant of standing: a town moves to another standing by the ruler's grant, usually on petition, possibly on conditions such as a minimum council. Each standing sets the town's offices and charter, its people's citizenship (with a status transition for magistrates under Latin rights), its liability to direct levies, and its right to set local dues. Parameters: the ladder of standings, conditions, granting actor, and what each standing sets. General in form (a French town's charter of liberties); the ladder is Roman.
- Plot change: owners divide and join plots and buildings by sale and rebuilding, and encroach on streets and public land, at rates, under the town's rules on demolition; an actor with authority can survey and reclaim public land. Parameters: rates of division, joining and encroachment, demolition rule, reclamation. General.
- Obligatory spending by officers: an officer spends a minimum of his own money on a public purpose, with an allowance of public money (magistrates' games in the west, liturgies in the east). Parameters: office, minimum, allowance, purpose. Possibly general.
- Benefaction: a household gives a building, games or food to the town, gaining honour and votes; towns compete through it in buildings and standing (see Settlements and their growth). Possibly general.
- Tenure chain: owner, head tenant and sub-tenants, with rent by kind of dwelling, a term and payment days. General.
- Rural letting: land let for a term, by an owner, a town or the state, directly or through a head lessee, for a money rent or a share of the crop, possibly with days of labour. Parameters: lessor, term, rent in money or share, labour owed. General (leases and champart in France).
- Vacant property decree: an actor with authority lets anyone take and build on sites in a place whose owners have not built on them, for a time. Parameters: place, conditions, term. Possibly general.
- Water network: sources of seasonal capacity, in m³ a day, feeding distribution tanks through conduits that can pass water between them, and serving uses in priority order; grants to named holders that lapse at death or sale; losses, part of which an office's staff can recover. Flow is a rate allotted each day, never a stock; a household's draw is counted once, when it is drawn. The aqueduct network is specific to Roman cities; its parts are general.
- Cistern: a stock of water in a dwelling, filled by rain on its roof and drawn down by its users. General.
- Carriage tariff: a cost in base units per tonne-km for each mode, the same for every good. Parameters: modes, rates. General.
- Building rules: limits on height, materials and frontages for new building, by street rank. General; also priors for generation.
- Carriage restriction: a mode of carriage forbidden in some places at some hours. Possibly general.
- Gateway seasons: a gateway closed or limited by season. General.
- Seasonal and local disease: mortality raised by season and a property of place. General.
- Census: a periodic count that sets lists, orders and assessments for entitlements, levies and offices. General.
- Elections: offices filled yearly from eligible candidates, with an entry fee. Possibly general (a commune's consuls); the result can be drawn without modelling the voting.
- Migration pull: migration into the city as a function of wages, entitlements and rural conditions. General.

## Sources

Ancient works are cited by section in the text. Frontinus is cited from Rodgers 2004, the Lex Ursonensis and the Tabula Heracleensis from Crawford 1996, and the Lex Irnitana from González and Crawford 1986.

- Andreau, J. 1974. Les affaires de Monsieur Jucundus. Rome: École française de Rome.
- Bagnall, R. S., and B. W. Frier. 1994. The Demography of Roman Egypt. Cambridge: Cambridge University Press.
- Blackman, D. R. 1978. "The volume of water delivered by the four great aqueducts of Rome." Papers of the British School at Rome 46.
- Bowman, A. K. 1994. Life and Letters on the Roman Frontier: Vindolanda and its People. London: British Museum Press.
- Brandon, C. J., R. L. Hohlfelder, M. D. Jackson and J. P. Oleson. 2014. Building for Eternity: The History and Technology of Roman Concrete Engineering in the Sea. Oxford: Oxbow Books.
- Brunt, P. A. 1971. Italian Manpower, 225 B.C.–A.D. 14. Oxford: Clarendon Press.
- Campbell, B. 2000. The Writings of the Roman Land Surveyors: Introduction, Text, Translation and Commentary. Journal of Roman Studies Monograph 9. London: Society for the Promotion of Roman Studies.
- Capasso, L. 2001. I fuggiaschi di Ercolano: paleobiologia delle vittime dell'eruzione vesuviana del 79 d.C. Rome: L'Erma di Bretschneider.
- Casson, L. 1971. Ships and Seamanship in the Ancient World. Princeton: Princeton University Press.
- Cottier, M., et al., eds. 2008. The Customs Law of Asia. Oxford: Oxford University Press.
- Crawford, M. H., ed. 1996. Roman Statutes. London: Institute of Classical Studies.
- Curtis, R. I. 1991. Garum and Salsamenta: Production and Commerce in Materia Medica. Leiden: Brill.
- Dilke, O. A. W. 1971. The Roman Land Surveyors: An Introduction to the Agrimensores. Newton Abbot: David & Charles.
- Duncan-Jones, R. 1982. The Economy of the Roman Empire: Quantitative Studies. 2nd ed. Cambridge: Cambridge University Press.
- Duncan-Jones, R. 1994. Money and Government in the Roman Empire. Cambridge: Cambridge University Press.
- Erdkamp, P. 2005. The Grain Market in the Roman Empire. Cambridge: Cambridge University Press.
- Foxhall, L., and H. A. Forbes. 1982. "Sitometreia: the role of grain as a staple food in classical antiquity." Chiron 12.
- Franklin, J. L. 1980. Pompeii: The Electoral Programmata, Campaigns and Politics, A.D. 71–79. Rome: American Academy in Rome.
- Frier, B. W. 1980. Landlords and Tenants in Imperial Rome. Princeton: Princeton University Press.
- Frier, B. W. 2000. "Demography." In The Cambridge Ancient History, vol. 11, 2nd ed. Cambridge: Cambridge University Press.
- Garnsey, P. 1988. Famine and Food Supply in the Graeco-Roman World. Cambridge: Cambridge University Press.
- Garnsey, P. 1999. Food and Society in Classical Antiquity. Cambridge: Cambridge University Press.
- González, J., and M. H. Crawford. 1986. "The Lex Irnitana: a new copy of the Flavian municipal law." Journal of Roman Studies 76.
- Hodge, A. T. 1992. Roman Aqueducts and Water Supply. London: Duckworth.
- Hopkins, K. 1978. Conquerors and Slaves. Cambridge: Cambridge University Press.
- Hopkins, K. 1980. "Taxes and trade in the Roman Empire (200 B.C.–A.D. 400)." Journal of Roman Studies 70.
- Horden, P., and N. Purcell. 2000. The Corrupting Sea. Oxford: Blackwell.
- Jongman, W. 1988. The Economy and Society of Pompeii. Amsterdam: Gieben.
- Joshel, S. R. 1992. Work, Identity, and Legal Status at Rome. Norman: University of Oklahoma Press.
- Laurence, R. 2007. Roman Pompeii: Space and Society. 2nd ed. London: Routledge.
- Morley, N. 1996. Metropolis and Hinterland: The City of Rome and the Italian Economy, 200 B.C.–A.D. 200. Cambridge: Cambridge University Press.
- Mau, A. 1899. Pompeii: Its Life and Art. Translated by F. W. Kelsey. New York: Macmillan.
- Mitchell, S. 1976. "Requisitioned transport in the Roman Empire: a new inscription from Pisidia." Journal of Roman Studies 66.
- Mouritsen, H. 1988. Elections, Magistrates and Municipal Élite: Studies in Pompeian Epigraphy. Rome: L'Erma di Bretschneider.
- Peacock, D. P. S. 1982. Pottery in the Roman World: An Ethnoarchaeological Approach. London: Longman.
- Peacock, D. P. S., and D. F. Williams. 1986. Amphorae and the Roman Economy: An Introductory Guide. London: Longman.
- Pitts, L. F., and J. K. St Joseph. 1985. Inchtuthil: The Roman Legionary Fortress Excavations 1952–65. Britannia Monograph 6. London: Society for the Promotion of Roman Studies.
- Poehler, E. E. 2017. The Traffic Systems of Pompeii. Oxford: Oxford University Press.
- Rea, J. R., ed. 1972. The Oxyrhynchus Papyri, vol. 40. London: Egypt Exploration Society.
- Rickman, G. 1971. Roman Granaries and Store Buildings. Cambridge: Cambridge University Press.
- Rickman, G. 1980. The Corn Supply of Ancient Rome. Oxford: Clarendon Press.
- Robinson, O. F. 1992. Ancient Rome: City Planning and Administration. London: Routledge.
- Rodgers, R. H., ed. 2004. Frontinus: De aquaeductu urbis Romae. Cambridge: Cambridge University Press.
- Saller, R. P. 1987. "Men's age at marriage and its consequences in the Roman family." Classical Philology 82.
- Saller, R. P., and B. D. Shaw. 1984. "Tombstones and Roman family relations in the Principate: civilians, soldiers and slaves." Journal of Roman Studies 74.
- Sallares, R. 2002. Malaria and Rome. Oxford: Oxford University Press.
- Scheidel, W. 1997. "Quantifying the sources of slaves in the early Roman Empire." Journal of Roman Studies 87.
- Scheidel, W. 2001. Death on the Nile: Disease and the Demography of Roman Egypt. Leiden: Brill.
- Scheidel, W. 2003. "Germs for Rome." In C. Edwards and G. Woolf, eds., Rome the Cosmopolis. Cambridge: Cambridge University Press.
- Scheidel, W. 2004. "Human mobility in Roman Italy, I: The free population." Journal of Roman Studies 94.
- Scheidel, W. 2005a. "Human mobility in Roman Italy, II: The slave population." Journal of Roman Studies 95.
- Scheidel, W. 2005b. "Real slave prices and the relative cost of slave labor in the Greco-Roman world." Ancient Society 35.
- Scheidel, W. 2014. "The shape of the Roman world: modelling imperial connectivity." Journal of Roman Archaeology 27.
- Scheidel, W., and E. Meeks. 2012. ORBIS: The Stanford Geospatial Network Model of the Roman World. https://orbis.stanford.edu.
- Scullard, H. H. 1981. Festivals and Ceremonies of the Roman Republic. London: Thames and Hudson.
- Shaw, B. D. 1987. "The age of Roman girls at marriage: some reconsiderations." Journal of Roman Studies 77.
- Shaw, B. D. 1996. "Seasons of death: aspects of mortality in imperial Rome." Journal of Roman Studies 86.
- Sherwin-White, A. N. 1973. The Roman Citizenship. 2nd ed. Oxford: Clarendon Press.
- Storey, G. R. 1997. "The population of ancient Rome." Antiquity 71.
- Temin, P. 2013. The Roman Market Economy. Princeton: Princeton University Press.
- Treggiari, S. 1980. "Urban labour in Rome: mercennarii and tabernarii." In P. Garnsey, ed., Non-Slave Labour in the Greco-Roman World. Cambridge: Cambridge Philological Society.
- Wallace-Hadrill, A. 1994. Houses and Society in Pompeii and Herculaneum. Princeton: Princeton University Press.
- Wallace-Hadrill, A. 2011. Herculaneum: Past and Future. London: Frances Lincoln.
- Zanker, P. 1998. Pompeii: Public and Private Life. Cambridge, Mass.: Harvard University Press.
