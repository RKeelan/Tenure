# Old Babylonian Mesopotamia: ruleset sketch

This is the untuned sketch of the Old Babylonian Mesopotamia ruleset. It states, in the simulation's terms, what the ruleset has to express about food supply, labour, tenure, credit, taxation, and how settlements were founded, grew and were abandoned, so that the mechanism set can be derived from it and from the other ruleset sketches together (see "Rulesets" in the [design](../Design.md)). Numbers are starting values with ranges and sources, not calibrated values. Where a figure is an estimate rather than a reported one, the text says so and says how it was made. Where evidence from another city, another kingdom or another century is borrowed, the text says that too.

The period is here because it differs from the [Imperial Rome](imperial-rome.md), [High Medieval France](high-medieval-france.md) and [Late Medieval England](late-medieval-england.md) sketches in ways that test the mechanism set: farming that depends on canals, money that is weighed silver with barley as a second standard, large palace and temple households beside private ones, loans at interest that end in bondage, and kings who cancelled debts by decree. The sketch spends its detail there and is brief where the period needs only what those sketches already describe.

The law collections are cited by paragraph in the numbering of Roth (1997): LH is the Laws of Hammurabi and LE the Laws of Eshnunna. The figures given from LH agree with the older translation of L. W. King, as the Avalon Project publishes it, except where the text notes that translations differ. Those from LE are given as later studies report them, and only the prices, hires and interest rates were checked, in Farber (2021). Letters are cited by volume and number of Altbabylonische Briefe (AbB), texts from Ur by volume and number of Ur Excavations Texts (UET), and royal inscriptions from Frayne (1990). Modern works are cited by author and year and listed under Sources. A figure marked "at second hand" was taken from a summary or quotation of the work cited, not from the work itself, and one marked "not checked" is given as it is generally reported and was not traced to its source.

## Scope

### Period

The ruleset covers 1822 to 1742 BCE, from the accession of Rim-Sin I of Larsa to the eve of the southern revolt against Samsu-iluna of Babylon, and is calibrated on Ur and the kingdom of Larsa in the 1750s, the last years of Hammurabi.

* Ur was a city of the kingdom of Larsa throughout Rim-Sin's sixty years, 1822 to 1763. Hammurabi of Babylon took Larsa in 1763 and ruled the south as a province from then until his death in 1750. His son Samsu-iluna held it until the cities of the south rose against him in 1742. The eighty years are one economy under two crowns, and documents from both sides of the conquest describe it.
* The houses of Ur that Leonard Woolley excavated stand as they were left when the city was sacked and emptied about 1740, and the archives found in them had been accumulating since Rim-Sin's reign and before (Woolley and Mallowan 1976; Van De Mieroop 1992). No other town of the period joins houses, streets and the papers of the people who lived in them so closely.
* The Laws of Hammurabi were set up in the last years of his reign, after 1755, and fall inside the period. His letters to his officers at Larsa, Sin-iddinam and Šamaš-ḫāzir, written between 1763 and 1750, show the Crown allotting land for service in the province Ur belonged to (Frankena 1966; Kraus 1968).
* The period ends before the collapse. Samsu-iluna's eleventh year is named, in the usual reading, for the destruction of the walls of Ur and Uruk (Horsnell 1999, at second hand; summaries of the name differ, and some have him building Ur's wall). Dated tablets all but stop at Ur, Uruk and Larsa between his tenth and twelfth years, about 1740 to 1738, and at Nippur and Isin about 1720, and the southern cities lay largely empty for centuries afterwards (Gasche 1989; Stone 1977; Farber 2021). That abandonment needs conditions of its own, and a scenario can end with it.

Evidence from outside the span is used where nothing inside it serves, and is marked. The main borrowings are the work norms, rations and yields of the Third Dynasty of Ur, three centuries earlier; the Laws of Eshnunna, from a kingdom on the Diyala about 1770; the palace archives of Mari on the middle Euphrates, of 1775 to 1761; the private archives of Sippar, in northern Babylonia, which run on to 1600; and the edict of Ammi-ṣaduqa of Babylon, of 1646, the one debt edict whose text survives.

Dates are in the Middle Chronology, the conventional one, in which Hammurabi reigned from 1792 to 1750. Absolute dates before about 1400 BCE are not fixed: the High Chronology sets every date 56 years earlier and the Low Chronology 64 years later. Tree-ring and radiocarbon dates from Anatolia support the Middle Chronology or one eight years lower (Manning et al. 2016). The order and length of reigns are firm, since each year had a name and lists of the names survive (Horsnell 1999), so the uncertainty moves the whole period and changes nothing inside it.

The period was one of war among a handful of kingdoms, ended by Hammurabi's conquests of 1764 to 1759, and for the south it was a late prosperity. Rim-Sin and Hammurabi both dug canals to bring it water, and within a generation of the period's end it had lost its water, its people or both. The ruleset's defaults describe a country in which land is plentiful and water and the labour to manage it are not: yields per seed are high, holdings are large by medieval standards, and half the land lies fallow each year.

### Region and scales

The ruleset's scope is the irrigated plain of southern Mesopotamia in the early second millennium BCE, from Sippar and Babylon in the north to the marshes at the head of the Gulf, the lands the period called Sumer and Akkad. Its goods, economy, tenures, levies and obligations are general systems with parameters, and regional forms are variants of them: the north of the plain around Sippar, where arable land was bought and sold more freely; the Diyala; and Mari, a palace state on a narrow irrigated valley upstream.

Its calibration region is the kingdom of Larsa, the province of Emutbal or Yamutbal after 1763: Ur, Larsa, Uruk, Eridu, Kutalla, Bad-tibira, Girsu and Lagaš, on the lower branches of the Euphrates. The starting values come from there, and its institutions are the worked examples.

The kinds of place the ruleset covers, each with an example:

- a royal capital of perhaps 20,000 to 40,000 people: Larsa, the seat of Rim-Sin, and Babylon, whose Old Babylonian levels lie below the water table and are almost unknown;
- an old cult city and port of about 10,000 to 20,000 (estimate, below), the reference town: Ur, with Nippur, Uruk and Sippar;
- a town of a few thousand on a canal, with a wall, a temple and a mayor: Kutalla, about 14 km from Larsa (at second hand), known from one family's archive (Charpin 1980);
- a fort or planned outpost of a hectare or two, founded by a king: Haradum, on the middle Euphrates, a walled square of about 1.5 ha laid out on a grid, whose dated tablets begin in 1724, just after the period (Kepinski-Lecomte 1992, at second hand), and Šaduppum, a walled administrative town of under two hectares near modern Baghdad, where the tablets of the Laws of Eshnunna were found;
- a village or hamlet of farmers, gardeners or fishermen on a canal, of which almost none has been excavated.

Whether a place has a wall, a harbour, a temple with regular offerings or a governor is a fact about that place, set in its scenario. The ruleset is exercised at two scales.

* The reference town is Ur at its own size. Ur is the reference town for what the simulation most needs: dwellings, streets, house sales, rents, loans and the business of households, from the houses and archives of two excavated quarters, and a great temple, that of the moon god Nanna, with its own accounts. Three things it lacks are taken from elsewhere and marked. It had no royal palace in this period: the king's seat was Larsa, about 40 km to the north-west (estimate from the sites' coordinates), and the palace's dealings are known from Larsa and, for a palace household's daily accounts, from Mari. It had no cloister of nadītu women like Sippar's (see Institutional households). And the division of houses among heirs is best followed at Nippur (Stone 1981; Stone 1987). Nippur and Sippar were considered as reference towns. Nippur's excavated quarters are smaller and it lay in another kingdom until about 1793; most of Sippar's tablets were dug without record of the houses they came from.
* Ur's own size is uncertain by a factor of several. Its walled mound is an oval of about 1,200 m by 800 m, some 60 ha, and was long taken as the whole city. A survey from aerial and satellite photographs and on the ground argues that the built-up area was much larger in its later periods, between 120 and 500 ha (Hammer 2019, from its abstract). At the 100 to 150 people a hectare commonly assumed for the towns of the plain (see Numbers for plausibility and generation), the walled mound alone holds 6,000 to 9,000 people. The sketch takes 10,000 to 20,000 for the city with what lay outside its wall (estimate).
* The large city is thinly attested. No city of the period has been excavated or surveyed as a whole, and none approached the size of Rome or Paris. Larsa's mound covers about 200 ha (at second hand), and Maškan-šapir, Larsa's second city, 72 ha inside its wall, was surveyed on the surface with its canals, harbours and quarters mapped (Stone and Zimansky 2004, at second hand). The large city in this ruleset is a capital of 20,000 to 40,000 people, built up from those two and from Ur, and its figures are estimates throughout.

A town's hinterland is the land its canals water, within about 15 km, and beyond it whatever can be reached by boat, since every town of the plain stood on a waterway. The outside world lies beyond the plain: the Gulf, reached from Ur by sea; Elam to the east; and the upper Euphrates and Tigris, down which timber, bitumen, metal and stone came.

Each section below gives the general form first, with Ur as the worked example, and marks what applies only to a capital.

### Calendar

The ruleset's dates are in the modern (Gregorian) calendar, with 24 equal hours a day, and simulated years are years of the period. The period's own calendar was lunisolar, and the ruleset has to generate it, because the terms of hire, the festivals and the temple's services were counted by its months and days.

* A month began at the evening when the new crescent was first seen, and had 29 or 30 days. Twelve months make about 354 days, eleven short of the solar year.
* The year began in spring, with the month Nisannu, about the time of the barley harvest. When the months had slipped too far against the seasons the king ordered an extra month, a second Ulūlu after the sixth month or a second Addaru after the twelfth. No fixed cycle governed this before the first millennium. A letter of Hammurabi to his governor at Larsa announces a second Ulūlu, and adds that a payment due in Babylon on the 25th of the following month is now due a month earlier by name, so that it arrives no later (AbB 2 14, at second hand).
* The months, in the Akkadian names of the standard Babylonian calendar: Nisannu, Ayyaru, Simānu, Du'ūzu, Abu, Ulūlu, Tašrītu, Araḫsamna, Kislīmu, Ṭebētu, Šabāṭu and Addaru. Scribes in the south wrote them with the Sumerian names of the Nippur calendar (Cohen 1993).
* There was no week. Days were counted within the month, and the days that mattered were those of the moon: the first, the seventh and the fifteenth, with others in some cities, were days of offerings, and the day the moon disappeared ended the month (Cohen 1993).
* Years were named, not numbered. Each year took its name from an act of the king in the year before, such as a canal dug, a wall built, a city taken or a statue dedicated, and contracts are dated by month, day and year name.

In the simulation the calendar is a rule: months alternate by the computed new moon at the town's longitude, and a thirteenth month is added in any year in which 1 Nisannu would otherwise fall before the spring equinox. That keeps 1 Nisannu between about 21 March and 19 April in modern dates (estimate; the period's own intercalation was less regular, and the new year could stray by a month or more). Dates in this sketch that are tied to the seasons are given in modern months.

Days on which work stops:

- No day of rest recurred as the Sunday of the medieval sketches does. Hire contracts of the period commonly add a clause stating the days in a month on which the hired person does not work, and the two that Farber (2021) quotes give three: "hired for one month, with three days off". That leaves about 318 days in a year of twelve months on which a person hired by the year could be required to work. This is a term of hire, not a rule of the calendar, and how many days anyone works is a result of the simulation.
- Festivals belonged to each city and its god. At Ur the great festivals of Nanna were the akītu, held twice a year, in spring and autumn, at the harvest and at the sowing; the first and seventh months are the usual statement for Ur (Cohen 1993, not checked for this sketch). A festival brought offerings, processions by boat and distributions of food more than a stoppage of work, and the sketch starts with six to ten festival days a year on which a third of urban labour is withdrawn (estimate).
- The heat set the working day in summer. At Nasiriyah, 16 km from Ur, the mean daily maximum in July is about 47 °C and the mean minimum in January about 7 °C (modern climate normals, at second hand). Daylight at Ur, at 31° N, runs from about 10 hours at midwinter to 14 at midsummer. The sketch starts working hours at daylight less one hour from October to April and daylight less five hours from June to September (estimate).

The agricultural year on the lower Euphrates, in modern months (Postgate 1992; Potts 1997; both at second hand for the months):

- August and September: canals cleared of silt while the river is lowest, and fields flooded to soften the ground and wash salt down.
- September to November: ploughing, and sowing with the seeder plough in October and November.
- November to March: the crop watered three or four times (Civil 1994).
- February to April: the hunger gap, when last year's barley runs low and loans are taken; date palms pollinated by hand.
- March and April: sheep plucked.
- April and May: barley harvest, at the same time as the river's flood.
- May and June: threshing and winnowing. Loans of barley fall due at the threshing floor, commonly in the third month. Bricks are moulded while there is water, straw and chaff, and the third month's Sumerian name is the month of the brick mould.
- June: sesame sown on irrigated land after the barley is off, to be harvested in October.
- July to September: the dead season in the fields, and the season of campaigns and of labour on the king's works.
- September and October: date harvest.

Terms and due dates follow the harvests more than the calendar: barley debts and rents at the threshing floor, date rents after the date harvest, house rents by the year or half-year from the day of the contract.

Reading sources:

- A date in a source is a day, a month and a year name. Lists of year names give the year's place in a reign, and the chronology above gives the reign's place in time.
- A Babylonian month cannot be converted exactly to modern dates for this period, because not every intercalary month is known. It can be placed within a month or so from the season.
- Modern works that give day-dates for the second millennium BCE give them in the Julian calendar extended backwards. To convert such a date to the modern calendar, subtract 16 days before 1 March 1801 BCE and 15 days from then until 28 February 1701 BCE. The spring equinox, 21 March in the modern calendar, fell on about 5 April in the Julian reckoning of the period.

### Money

Money was silver, weighed. There were no coins. Silver passed as scrap, rings and coils, cut to the weight needed and weighed on a balance against stone weights, and larger sums were kept in sealed bags (Powell 1987–90).

* The units were units of weight: the talent of 60 minas, the mina of 60 shekels, and the shekel of 180 grains (Akkadian uṭṭetum, written with the sign for barley, ŠE). A mina weighed about 500 g, a shekel about 8.3 g and a grain about 46 mg (Powell 1987–90).
* Accounts were kept in shekels and minas, with fractions of a shekel in sixths, thirds and halves and small sums in grains.
* The ruleset's money of account is silver by weight. The simulation holds all money as a whole number of the base unit, one hundredth of a grain: a grain is 100 units, a shekel 18,000, a mina 1,080,000 and a talent 64,800,000. A hired man's day at 6 grains (LH §273) is 600 units, close to the labourer's day of the other sketches in their own base units. Prices are held finer than the base unit, in fixed point.

Barley was a second standard, and for most households the usual one. Wages, rents, hires, loans and dues were stated in barley as often as in silver, and paid in it.

* The law collections treat a gur of barley, about 300 litres, as the equivalent of a shekel of silver. The Laws of Eshnunna open with a list of what a shekel buys: 1 gur of barley, 3 qa of fine oil, 12 qa of sesame oil, 15 qa of lard, 40 qa of bitumen, 6 minas of wool, 2 gur of salt, 1 gur of potash, 3 minas of copper or 2 minas of worked copper (LE §1; the barley, oils and wool as Farber 2021 quotes them, the rest not checked against a translation). Its hire rates are given both ways at that rate: a harvester's day is 20 qa of barley or 12 grains of silver (LE §7), and a wagon with its oxen and driver 100 qa or a third of a shekel (LE §3). At that rate a qa of barley is 0.6 grain of silver, 60 base units.
* A payment stated in silver could be made in barley. An alewife who refuses barley for beer and demands silver by a heavy weight is punished (LH §108), and a debtor without silver may pay a merchant in barley or in goods (LH, in the damaged section after §65).
* The two standards carried different interest: a fifth on silver and a third on barley (LE §18A; LH, in the same damaged section).
* The equivalence was a norm: the rate at which scribes reckoned, wages in barley and silver were set against each other, and a debt in one could be paid in the other. It was also close to the ordinary price. Barley prices recorded in contracts and accounts scatter widely, from a third of a shekel the gur to five shekels; with loans set aside, which price barley high, they average about a shekel the gur under Rim-Sin, with spikes, and less than a shekel from 1761 to 1740 (Farber 2021; see Prices). Kings boasted of better: an inscription of Sin-kāšid of Uruk, a generation before the period, claims that in his reign a shekel bought 3 gur of barley, 12 minas of wool, 10 minas of copper or 30 qa of oil (Frayne 1990, at second hand; the figure for oil is damaged).

The simulation holds money of account and does not model the metal, as in the other sketches. Three things follow that the other sketches do not have to face (see What the mechanisms must express). An obligation may be denominated in a good, barley above all, and stays in that good until it is paid. The same good has an official equivalence and a market price, and they differ. And silver the good, which smiths work and the rich hoard as rings and ornaments, is the same stuff as money, at 120 shekels to the kilogram; the plain had no silver of its own, so money entered it only through trade with the outside world.

### Units of measure

Measures were standard in name across the plain and varied in size from city to city and from one measuring vessel to another; contracts often name the vessel, such as the measure of the god Šamaš or of the palace. The ruleset stores and states every quantity in SI units, and uses the values below, from Powell (1987–90), to convert figures from sources.

- Capacity: the qa (Sumerian sila), about 1 litre; the sūtu of 10 qa; the pānu of 60 qa; the gur (kurru) of 300 qa, about 300 litres. Barley, dates, sesame, flour, oil and beer were all measured by capacity. The sketch takes barley at 0.65 kg a litre, so a gur of barley is about 195 kg and a qa about 0.65 kg; published values run from 0.62 to 0.77 (Ellison 1981, at second hand, for the higher).
- Weight: the mina, about 500 g, and the talent, about 30 kg, for wool, metal and silver. The traders of Dilmun used a mina of their own, 2⅔ times as heavy (see Trade with the Gulf).
- Length: the cubit (ammatu), about 0.5 m; the reed of 6 cubits; the nindan or rod of 12 cubits, about 6 m; the cord of 10 rods; and the bēru of 1,800 rods, about 10.8 km, also a measure of time on the road.
- Area: the sar or garden plot, a square rod, about 36 m², with its sixtieth, the area shekel of 0.6 m²; the iku of 100 sar, about 0.36 ha; and the bur of 18 iku, about 6.48 ha. Houses and their parts were measured in sar and its sixtieths, orchards in sar and iku, fields in iku and bur.
- Volume: the volume sar, an area sar one cubit deep, 18 m³, and its sixtieth, 0.3 m³, for earth moved and walls built.
- Counts: bricks by a brick sar of 720; boats by the gur of barley they carry, so that a boat of 60 gur carries about 18 m³, some 12 t.

The ruleset's units for each good are given in the next section.

## Goods

The simulation tracks a good only if a household, an establishment or a levy treats it differently from the goods around it. The goods serve a town anywhere on the plain. Each has the unit the ruleset stores it in and, where sources measured it differently, the measure to convert from.

The plain had clay, reeds, water, barley, dates, sheep and fish, and almost nothing else. It had no metal ore, no stone better than soft limestone at its edges, and no timber but palm, poplar and tamarisk. Every metal, every hard stone and every long beam came from the outside world, and the list below marks them.

Grain and its products:

- barley (kg; by the gur, about 195 kg, and the qa), the staple, eaten as bread and porridge, drunk as beer, fed to plough oxen, paid as wages and rents, and lent;
- emmer and wheat, as one good (kg), a minor crop by this period, for offerings and fine flour;
- flour (kg), ground from barley on a hand quern, by the women of each household or by gangs of women and captives in the palace and temple;
- malt (kg), barley sprouted and dried, with the baked beer loaves made from it counted as malt;
- beer (litre), brewed from malt and barley, unfiltered and weak, the daily drink of everyone, which keeps only a few days.

Bread is baked in each household's own courtyard oven from its flour and is not a good. Institutions issue flour, bread and beer to their people; the simulation issues flour and beer.

Other food:

- dates (kg; by the gur), the second staple, eaten fresh and dried, and the source of the only sweetener, date syrup, which is not tracked apart;
- sesame (kg; by the gur), the oil seed, a summer crop;
- sesame oil (litre; by the qa), for food, for lamps, and for anointing the skin, which was a need and not a luxury: oil stands beside barley and wool in every ration;
- pulses, lentils, chickpeas and broad beans, as one good (kg);
- onions, garlic and leeks, as one good (kg), eaten daily and grown on a scale that made garlic one of the goods the palace sold through its merchants;
- garden produce, cucumbers, lettuce, figs, pomegranates and apples, as one good (kg), grown under the palms;
- fresh fish (kg), from the canals, rivers and marshes;
- dried and salted fish (kg), which keeps and was traded and issued as rations;
- meat, mutton, goat, beef and pork, as one good (kg), eaten rarely by most households and daily by the gods, whose offerings were shared among the temple's staff;
- lard and animal fat (kg);
- ghee and cheese, as one good (kg), delivered by herdsmen as part of what they owed;
- salt (kg), gathered from the salt flats of the plain itself and cheap, at 2 gur to the shekel (LE §1).

Fodder and fuel:

- straw and chaff (kg), fodder, and the temper of mud brick;
- reeds (kg), cut in the marshes and canal banks: fuel, fodder for cattle, and the material of mats, baskets, roofs, fences, huts and boats;
- brushwood, palm fronds and dung, as one good (kg), the fuel of households;
- charcoal (kg), for smiths.

Lamps burn sesame oil or animal fat.

Water:

- water (litre), as in the High Medieval France sketch: a canal, a stretch of river or a well has a capacity, and households draw from it by the jar. Irrigation water is not this good. It is a flow in a canal, allotted among fields, and is described under Food supply.

Building materials:

- mud brick (piece; by the brick sar of 720), moulded from earth, water and straw and dried in the sun, the walling of nearly everything;
- baked brick (piece), fired with reeds and brush, many times the cost of mud brick, for the lower courses of good houses, drains, pavements, quay walls and the facing of temples;
- palm and poplar timber (m³), the local wood, short and soft, for roof beams, doors and boat frames;
- imported timber (m³), cedar, cypress and other long straight wood from the mountains of Syria and Iran, floated down the rivers, for temple roofs, large boats and the best doors;
- bitumen (kg), from seepages at Hit on the middle Euphrates and elsewhere upstream, the waterproofing of boats, baskets, drains and bathrooms and the mortar of baked brick;
- reed mats (m²), laid over the beams of a roof under its mud, and used as flooring and screens;
- stone (kg), imported: basalt for querns, hard stone for door sockets, weights and seals.

Earth for bricks and mud plaster is dug where it is used and is not tracked.

Cloth and leather:

- wool (kg; by the mina), plucked from sheep in spring, the fibre of nearly all clothing and the plain's chief export after it was woven;
- woollen cloth and garments, as one good (kg), woven in households and in the workshops of the palace and temple, and issued or bought as whole garments;
- linen (kg), from flax, a minor cloth of temples and the rich;
- potash (kg; by the gur), plant ash used to wash wool, to full cloth and to clean, at 1 gur to the shekel (LE §1);
- hides (piece);
- leather (kg), with the sandals, bags, waterskins and harness made of it.

Metals:

- copper (kg; by the mina and talent), imported, in this period mostly through Dilmun in the Gulf;
- tin (kg), imported from the east through Elam, alloyed with copper to make bronze;
- tools and vessels of copper and bronze (kg): sickle blades, hoes, axes, knives, cauldrons;
- arms (kg), spearheads, axes and daggers of bronze;
- silver (kg), imported, the stuff of money, and worked into rings, ornaments and vessels;
- gold (kg), imported, for ornaments and the furnishing of temples;
- jewellery and plate (kg), the worked silver and gold of rich households and of the gods;
- precious stones, carnelian, lapis lazuli and pearls, as one good (kg), imported from the Gulf and from Iran and beyond.

Wares and vessels:

- pottery (kg), made everywhere;
- baskets (piece), of reed and palm leaf, coated with bitumen to carry earth and water, the tool of all digging;
- querns (piece), a pair of grinding stones, which every household needs and which wear out;
- rope (kg), of palm fibre and reed;
- doors and furniture, as one good (piece). A wooden door was movable property: divisions of inheritance list doors beside rooms, and a tenant might bring his own;
- ploughs and wagons, as one good (piece), with the seeder plough the costliest tool of a farm;
- boats, held as carrying capacity (tonne of burden; sources give it in gur), of reed and wood coated with bitumen.

Temple goods:

- aromatics, cedar and juniper resin, incense and scented oil, as one good (kg), imported, burned and poured before the gods.

Livestock:

- sheep and goats, as one good (head);
- cattle (head), oxen for the plough and cows for the dairy herds of temples;
- donkeys (head), the only pack and riding animal. Horses were rare and camels not yet used;
- pigs (head), kept in town;
- ducks and geese, as one good (head).

Writing material is clay and is not tracked. Slaves are persons with a status, not goods, but they were bought and sold, as in the Imperial Rome sketch.

That is 56 goods, well inside the design's ceiling of 100. The list is shorter than the other sketches' because the plain made few things and because much of what a household used it made for itself.

## Food supply

### Water and the river

Ur has about 130 mm of rain a year (modern normals for Nasiriyah, at second hand), a third of what barley needs. Every field was watered from a canal, and a rural unit's harvest was limited by the water that reached it, not by its land.

* The Euphrates on the plain ran in several branches on raised beds of its own silt, above the land on either side, so water could be led from it by gravity. Primary canals, many of them old river branches, were the king's work. Secondary canals led off them to the fields of a village or an estate, and field ditches off those. Fields were long strips with a short side on the canal, running down the slope of the levee, so that as many as possible touched the water (Liverani 1990, on fields of the Third Dynasty).
* The river's timing was wrong for cereals. The Tigris peaks in April and the Euphrates in early May, on the snowmelt of Anatolia, when the barley is ripe or being cut, and both are lowest in September and October, when the fields need water for ploughing and sowing (Adams 1981, at second hand). On the Nile the flood came before the sowing and withdrew; here it came at the harvest and had to be kept out. April and May carry about 36% of the Euphrates' yearly flow (modern gauging, at second hand).
* So the canal system had two jobs: to hold enough water in autumn and winter, behind weirs and regulators of reed, earth and brick, and to keep the spring flood off the standing crop behind levees. A flood in a year of high water, about one year in three or four, could destroy ripe crops on low ground (Verhoeven 1998, cited by Paulette 2012).
* Water had no natural drain. The plain falls only a few centimetres in a kilometre, the groundwater is salt, and every watering left a little salt in the soil. Farmers managed it by leaving half the land fallow each year, which let the water table fall and deep-rooted weeds dry the subsoil, and by flooding the fields before ploughing to wash the salt down (Gibson 1974).
* The damage was cumulative where the fallow was skipped. Jacobsen and Adams (1958) argued from temple and estate accounts that yields in the south fell from about 2,540 litres a hectare around 2400 BCE to 1,460 around 2100 and about 900 at Larsa around 1700, and that wheat, which tolerates salt less than barley, fell from a sixth of the crop to nothing over the same centuries. Powell (1985) disputed the comparison, holding that the three figures come from accounts of different kinds and that salinity was local and managed. Both sides agree that the fields of this period grew barley almost alone, and that land near the canals' tails turned to salt and marsh.
* A river branch could move. When the Euphrates shifted its main flow to a western branch, or a king upstream dammed or diverted a channel, the towns on the old course lost their water in a season. Rim-Sin named several of his years for canals dug, and Hammurabi's thirty-third year is named for a canal called "Hammurabi is the abundance of the people", said to bring lasting water to Nippur, Eridu, Ur, Larsa, Uruk and Isin (Horsnell 1999, at second hand). The abandonment of those same towns twenty years later is usually connected with the loss of that water, by neglect, by a shift of the river or by Samsu-iluna's own act (Gasche 1989; Stone 1977).

In the simulation a canal is a facility with a capacity in cubic metres a day that changes with the season, lowest in autumn and highest in late spring. It serves the rural units and fields along it in order from its head, so that those at the tail go short first. It needs labour every year to keep its capacity, owed by those it serves (see Water and public works). Each unit of land has a salinity that rises with every crop watered and falls with every year of fallow, and that lowers the yield. A unit whose canal fails grows nothing.

The water a crop needs is not attested. The sketch starts at 5,000 m³ a hectare for a crop of barley, range 4,000 to 7,000, in a first flooding and four waterings (estimate from the modern irrigation of winter cereals in Iraq).

### Seed and yields

Barley was sown by a plough with a seed funnel, which dropped the grain into the furrow, where broadcast sowing wastes most of it. The result was a return on seed several times that of the medieval sketches, on land that yielded no more by area.

* Seed. The common rate under the Third Dynasty of Ur was 1 gur to the bur, 300 qa on 6.48 ha, with half as much again as fodder for the plough oxen (Englund 2011, at second hand). That is about 46 litres or 30 kg a hectare, against 130 to 200 kg in the other sketches. The Farmer's Instructions, a Sumerian text copied in the schools of this period, sets eight furrows to the rod and the seed two fingers deep (Civil 1994).
* Yield. The accounting norm of the Third Dynasty was 30 gur to the bur, about 1,390 litres or 900 kg a hectare, thirty times the seed (Maekawa 1984, not checked for this sketch). For this period the evidence points two ways. Jacobsen and Adams's figure for Larsa is about 19 gur to the bur, and Renger (1987, at second hand) took 20 as the period's average. Against that, field leases of northern Babylonia under Hammurabi and Samsu-iluna set rents of about a gur to the iku, 18 gur to the bur, which as a third of the crop implies 54; the Laws of Hammurabi set 60 gur to the bur as the penalty for a field grazed off late (LH §58), beside 10 and 20 for lesser cases (LH §§44, 57); and Stol (2004, at second hand) holds 60 not implausible. A century later the same leases ask 6 to 8 gur to the bur (Farber 2021, for the leases and both opinions). The Laws of Hammurabi assess a tenant who has not worked a field at the yield of his neighbours (LH §42), which says that yields differed from one district to the next.
* Starting values: seed 30 kg a hectare; yield 20 gur to the bur, about 925 litres or 600 kg a hectare sown, the only figure from the calibration region, with a range of 12 to 55 gur (360 to 1,650 kg) to take in the northern leases; so a return of twenty for one. With half the arable fallow, a hectare of arable gives 300 kg a year. The spread is wide enough to change what a holding supports, and the yield is one of the first values a run should test.
* Salinity lowers these. The sketch starts with the yield falling by a tenth for each crop taken without an intervening fallow, and recovering by as much for each fallow year, down to a floor of a third (estimate, to give the mechanism a starting value; nothing in the sources measures it).

The plough team is the scarce capital of a farm. Four or six oxen drew the seeder plough, with a ploughman and two or three drivers, and the oxen ate barley through the ploughing season. The Laws of Hammurabi give a farm manager 8 gur a year and an ox-driver 6 (LH §§257–258), and hire an ox for a year at 3 or 4 gur (LH §§242–243). The sketch starts one team at 20 ha sown a season (estimate).

The harvest needs many hands for a few weeks. A reaper is taken to cut a third of a hectare a day (estimate), so a bur sown takes about twenty reaper-days, and as many again to bind, cart, thresh with oxen and winnow. Landholders secured the labour months ahead: a common contract of the period is a loan in the lean season to be repaid in reapers at the harvest (see Credit and debt). The Laws of Eshnunna pay a reaper 20 qa of barley a day and a winnower 10 (LE §§7–8). At the norm of a shekel the gur, the reaper's 20 qa is twice the hired man's ordinary day of 6 grains.

### Dates

The date palm was the plain's second staple and its only tree crop. It tolerates salt and standing water that barley does not, it fruits in autumn, and an orchard on a canal bank near a town gave several times the food of the same area of barley.

* Planting and bearing. A palm grown from an offshoot bears from about its fifth year and lives sixty or more (Joannès 2001, at second hand). The Laws of Hammurabi give a gardener who plants an orchard four years to raise it and divide it equally with the landowner in the fifth, the owner choosing his half first (LH §60).
* Density. One tablet of the period counts 25 palms on 70 sar, about 100 to the hectare, which is also the density of traditional orchards at Basra (Pruessner 1920, at second hand).
* Labour. Palms are pollinated by hand in early spring, one male tree serving fifty to a hundred females, and picked in September and October. A gardener who pollinates and tends an owner's orchard keeps a third of the dates and gives two-thirds (LH §64).
* Yield. Not attested as an average; Pruessner (1920) gives 300 qa as the most a tree was reckoned to bear. The sketch starts at 50 kg a tree, range 30 to 100, so 5 t a hectare (estimate from traditional cultivation in Iraq).
* Vegetables, onions, garlic and fruit trees grew in the shade between the palms, so an orchard is also a garden.
* An orchard is capital. It takes five years to make, it can be sold, pledged and inherited where arable often could not, and an enemy who cuts it down does damage that lasts a generation. Felling another man's tree cost half a mina of silver (LH §59).

In rations dates stood beside barley, measure for measure: workers at Lagaba, in the north, were issued a qa of barley and a qa of dates a day (Ellison 1981, at second hand). In price they stood below it. The overseer of the merchants of Larsa reckoned dates at 2 gur to the shekel in five texts of 1757 to 1743, half the norm for barley (Farber 2021).

### Sesame, herds and fish

* Sesame was sown in early summer on barley land after the harvest, grew for three or four months, and was cut in October (Fiette 2018, at second hand). It needs water when the river is falling, so only land near a good canal could grow it. In a contract from Larsa the tenants keep two-thirds of the sesame and the owner takes a third (BIN 7 177, at second hand). Its yield is not known. The sketch starts at 300 kg of seed a hectare and 0.25 litre of oil from a kilogram of seed (estimates from traditional pressing).
* Sheep grazed the fallow, the stubble and the steppe beyond the canals, and were plucked in spring. The norm was 2 minas of wool, about 1 kg, from a ram or wether and less from a ewe; the flocks of Ur under the Third Dynasty averaged about 0.75 kg (Sallaberger 2014, at second hand). Flocks belonged to the palace, the temples and rich households and were kept by herdsmen on yearly contracts (see Contracts for a quota). Fields were closed to flocks from a date announced at the city gate, after which a shepherd who grazed a field owed 60 gur to the bur (LH §58).
* Cattle were few and costly: plough oxen, fed on barley and straw, and the dairy herds of the temples.
* Fish from the canals and marshes were the common protein. The palace owned fisheries and let them to crews who owed a quota; dried fish was among the goods it sold through merchants (Stol 1982).

### Year-to-year variation

No series of harvests survives from the period. What can be said is about causes, and they differ from those of the other sketches: rain mattered little, and water supply, flood and war mattered a great deal.

* Low water at sowing. A dry winter in Anatolia a year earlier leaves the river low in autumn, and every unit on a canal goes short together, the tail first.
* Flood at harvest. High water in April and May breaches levees and drowns ripe barley on low ground.
* Canal failure. A breach, a silted intake or a neighbour upstream taking more than his turn cuts off the units below.
* War. An enemy could dam a river above a town or cut its canals, and armies campaigned after the harvest, when the grain was on the threshing floor.
* Locusts and blight, which the letters mention and which cannot be counted.

Starting values, all estimates: a coefficient of variation of 0.2 for a unit's barley yield, with a correlation of 0.8 between units on the same canal and 0.4 across the region; a damaging flood in one year in four, striking the lowest tenth of the land; dates varying half as much as barley and independently of it. The independence of dates and barley, harvested six months apart, is the household's first insurance.

### Storage and loss

* Barley was stored threshed, in the granaries of the palace and temples, in the storerooms of houses, and in sealed heaps on the threshing floor. A man who stored grain in another's house paid 5 qa on the gur a year, one-sixtieth (LH §121), and the keeper answered for any loss (LH §120).
* No loss rates are attested. The sketch takes the starting values of the Imperial Rome sketch, 2% a year in a large granary and 5% in a household store, with 10% where the store is damp (estimates). The summer is hot and dry enough that barley keeps.
* Dates keep a year, dried. Sesame oil keeps. Beer keeps a few days: the sketch starts it at a loss of half its stock after five days (estimate). Fresh fish spoils in a day in summer.

### Carriage

Everything heavy moved by water. Every town stood on a canal or a river branch, and the rate for a boat was a small fraction of the rate for a donkey.

* Boats. The ordinary cargo boat was reckoned at 60 gur, about 12 t of barley. Its hire was a sixth of a shekel, 30 grains, a day (LH §277), five times a hired man's day; a smaller boat cost 3 grains a day going one way and 2½ the other (LH §§275–276). A boatman was hired at 6 gur of barley a year (LH §239). In the Laws of Eshnunna a boat's hire is 2 qa a day for each gur of its capacity (LE §4).
* Speed. A boat drifts and is poled downstream and is towed upstream by men walking the bank. The sketch starts at 30 km a day downstream and 15 km upstream with four haulers (estimates; the towing records of the Third Dynasty were not checked for this sketch).
* Donkeys and wagons. A donkey carries about 75 to 90 kg, the load of the Assyrian caravans to Anatolia a century earlier (estimate, borrowed from that trade). A donkey and its driver cost a sūtu of barley each a day (LE §10), together 12 grains of silver. A wagon with oxen and driver cost 100 qa a day in the Laws of Eshnunna (LE §3) and 180 in the Laws of Hammurabi (LH §271).
* Porters carried goods within the town, from the quay to the house.

Starting rates, derived from those hires and speeds (estimates): by boat downstream, 35 grains a day for 12 t over 30 km, about 0.1 grain a tonne-kilometre, 10 base units; by boat upstream, with haulers, about 0.3 grain; by donkey, 12 grains a day for 80 kg over 25 km, about 6 grains. Land carriage costs sixty times as much as a boat with the current. At a shekel the gur a tonne of barley is worth about 920 grains, so 100 km costs 1% of its value downstream, 3% upstream, and 65% on donkeys. Grain did not leave a place that had lost its canal, and a town could draw on the whole plain so long as the waterways were open.

The city itself had water inside it. Canals ran through the larger towns and harbours lay within the walls (see Numbers for plausibility and generation), so a quay is a gateway inside the city plane, and the street graph has to carry boats on some of its segments.

Trade with the outside world is described under Taxation and transfers.

### Markets and provisioning

How far the plain had markets is disputed among historians. What the documents show is that most households got most of their food without buying it, in one of three ways, and that the simulation has to provide for all three beside purchase.

* From their own land. A household with a field, an orchard or a share of one ate its own barley and dates.
* By ration or allotment. The people of the palace and the temples were issued barley, oil and wool, or held a field in place of them (see Labour).
* By share. A tenant kept two-thirds of the crop, a gardener a third, a holder of a temple office a portion of the offerings.

Purchase filled the gaps: beer from the alewife, fish, onions, oil, pottery and metal goods, and barley itself in the lean months. Sales took place at the quay, which gave its name, kārum, to the merchants' body; at the city gate; and in a street the texts call the street of purchases. The ruleset gives each class a share of its staples that it buys, low for all but labourers, craftsmen and the households of merchants and officials (estimates under Classes).

Two things stand where the other sketches have market regulation.

* The royal equivalences. Law collections and inscriptions state what a shekel buys and what each kind of worker, animal and boat is hired for (LE §§1–11; LH §§215–277). They are norms for contracts and courts, the rate at which a debt in one good may be paid in another, and a king's statement of what a just price is.
* The alewife. The sābītum, a woman who brewed and sold beer from her house, is the one retailer the laws regulate. She sold on credit against the harvest: a jar of beer advanced is repaid with 50 qa of barley at the harvest (LH §111). She had to take barley in payment at the proper rate (LH §108). She paid the palace a due for her trade, and a debt edict cancelled what her customers owed her (see Remission by royal edict).

### Stockholders

* The palace and the temples held the largest stocks, the receipts of their own land, and paid most of them out again as rations.
* Rich households, merchants and temple officials held barley beyond their needs and lent it.
* Ordinary households held what their harvest or their rations gave them and ran short before the next harvest in a bad year.

The design's stock release rule, by which stockholders sell faster as the price rises, takes a different form here. Barley passed from those who had it to those who had run out as a loan, in late winter and spring, to be repaid at the threshing floor with a third added. The seasonal rise in the price of grain was collected as interest. A household that could not repay lost its pledge, and what follows from that is the period's form of dearth.

### Consumption per head

The period's own measure of what a person needs is the ration. Under the Third Dynasty of Ur and after, a working man was issued 60 qa of barley a month, some men 40 or 30, a woman 30 or 40, and a child 10 to 20, with wool once a year and oil (Gelb 1965, not checked for this sketch; Ellison 1981, at second hand, for the barley). Sixty qa a month is 2 litres or 1.3 kg a day, about 470 kg a year.

- Barley: a man's ration of 470 kg a year is more than a man eats. Barley has its husk, and a third of it is lost in cleaning and grinding or goes into beer. The sketch starts at 350 kg of barley per adult-male equivalent per year, range 300 to 400, as bread, porridge and beer together, or about 250 to 280 kg a head averaged over all ages (estimate, from the calorie needs used in the other sketches at about 3,300 kcal a kilogram of barley and three-quarters of calories from grain and beer). What is left of a ration feeds a dependant or is exchanged.
- Beer: 1 to 2 litres a day for an adult. Ordinary beer took its own volume of barley, a qa for a qa (Damerow 2012, at second hand, for the Third Dynasty), and the sketch counts half of that barley's food value as reaching the drinker (estimate).
- Dates: 30 to 100 kg a head a year, replacing barley weight for weight where a household has them (estimate).
- Sesame oil: 4 to 6 litres a head a year, for food, light and the skin (estimate from rations of about half a qa a month).
- Wool: 3 to 4 minas, 1.5 to 2 kg, a year for an adult, the weight of one garment (Gelb 1965, not checked for this sketch).
- Fish, onions and pulses daily; meat on feast days.
- Salt: 5 kg a head a year (estimate).
- Fuel: about 1 t a household a year, most of it reeds, brush and dung, for cooking; winters are mild (estimate).
- Water: 10 to 20 litres a head a day, carried from the canal (estimate).

Grinding is the hidden cost of bread. With a hand quern a woman grinds perhaps 5 to 7 kg of flour in a full day; the quotas of the grinding women of the Third Dynasty were 10 qa of fine flour or 20 of coarse (Englund 1991, not checked for this sketch). A household of five eating 2.5 kg of barley a day as bread spends three to four hours of a woman's day at the quern (estimate). The simulation charges those hours as it charges the trip to the well.

A check on the wage. A household of five is about 3.5 adult-male equivalents and needs about 1,225 kg of barley a year, a little over 6 gur.

- A farm hand hired by the year at 6 to 8 gur (LH §§257–258) is paid 1,170 to 1,560 kg: the yearly hire is a family's barley, with little over.
- A hired man at 6 grains of silver a day for five months and 5 grains for seven (LH §273), with three free days a month, would earn about 9¾ shekels in a year if hired every day, which at a shekel the gur is 1,900 kg of barley. Men hired by the month or year in contracts were paid about 8 to 8½ shekels a year (see Wages), which is 1,560 to 1,660 kg. Either feeds the household with a quarter to a third over for everything else. That is an assumption about one household for this check, not what the simulation pays.
- The same household needs about 5 minas of wool and 20 litres of oil a year, about a shekel and two shekels at the rates of the Laws of Eshnunna, so clothing and oil add about two-fifths to the cost of its barley.

### Prices

The starting prices are the equivalences of the Laws of Eshnunna, as the period's own statement of a normal price, checked against the prices collected from contracts, receipts and accounts of 2000 to 1600 by Farber (2021), whose means are given where they exist. His collection covers the whole plain and four centuries, and its ranges are wide.

- barley: a gur to the shekel as the year's mean, 0.92 grain a kilogram (LE §1). Prices of 1749 to 1739 run about 0.4 shekel the gur in the five months after the harvest and 0.66 in the rest of the year, a rise of over half, and the sketch starts the seasonal swing at a fifth below the mean after the harvest and a quarter above it before the next (Farber 2021, for the prices; the swing is an estimate from them);
- dates: 2 gur to the shekel, the commonest price at Larsa in the 1750s and 1740s (Farber 2021);
- sesame: 4.5 shekels the gur, the mean of eighteen prices that run from 1.1 to 10.3 (Farber 2021);
- sesame oil: 12 qa to the shekel, 15 grains a litre (LE §1), with recorded prices averaging well above that;
- wool: 6 minas to the shekel, 60 grains a kilogram (LE §1);
- salt: 2 gur to the shekel (LE §1);
- copper: 3 minas to the shekel, 120 grains a kilogram, and worked copper 2 minas (LE §1);
- a slave: 20 shekels, the sum the Laws of Hammurabi set for a slave's death (LH §§116, 214, 252) and the commonest price for a man in sales. The means are 24.5 shekels for a man, in 93 sales from 6 to 107 shekels, 17.6 for a woman, about 12 for a boy and 7 for a girl (Farber 2021);
- an ox: 12.6 shekels, range 4.5 to 48; a cow 6.9; a sheep 1.3, range 0.4 to 2.5; a donkey about 13 (Farber 2021);
- a field: 5.4 shekels the iku, so about 100 shekels the bur, with a mean size sold of 8.8 iku; an orchard 20 shekels the iku, four times the price of a field, with a mean size sold of about an iku. At Ur and Larsa orchards sold for 13 to 15 shekels the iku (Farber 2021);
- houses and house rents: see Tenure.

Oil is worth about twenty times its volume in barley and wool fifty times its weight, so a household's oil and clothing are a real share of what it spends even when its bread costs it nothing in silver.

Prices in the calibration decade were low. After the conquest of Larsa the recorded prices of the south run about a quarter below these norms, and under Samsu-iluna before the revolt lower still (Farber 2021). The norms are the starting values, and the low prices of the 1750s are something a run should be able to produce from good harvests and open canals.

### Dearth

No town of the period kept a public granary for its citizens, and none fixed the price of bread, since few bought bread. A bad year reached a household as debt.

* A household short of barley before the harvest borrowed it at a third, pledging its field, its house or a member of the family.
* If the harvest failed as well, the debt stood. The Laws of Hammurabi let a debtor whose crop was destroyed by storm or flood, or failed for want of water, suspend his payment for that year and owe no interest for it (LH §48).
* A debtor who could not pay gave up the pledge, or sold or handed over his wife, son or daughter to work for the creditor (see Credit and debt), or fled.
* The temples lent to the poor and the sick on easier terms, and ransomed captives whose families could not (LH §32).
* The king's remedy came after the fact. When arrears and bondage had piled up he cancelled debts by edict (see Remission by royal edict).

One dearth falls inside the period. From Rim-Sin's thirty-ninth year to his forty-second, 1784 to 1781, the kingdom of Larsa was short of grain. The king sent merchants to Ešnunna to buy barley, and the boats were held up by disputes and by a river too low to float them (Charpin 2004, at second hand). An account from Larsa of 1784 prices dates at 21 shekels the gur, forty times their price thirty years later, flour at 50 shekels the gur and sesame oil at five times its mean (Farber 2021). The palace's remedy was to import, through its merchants and by water, and the prices show how little that did within the year.

The institutions' own people were insured in a way private households were not: a ration is owed whatever the price of barley.

## Labour

### Statuses of person

A status is legal standing, separate from class. The Laws of Hammurabi sort people into three, and practice adds others.

* Awīlum. The word means "man", and in the laws a person of full standing. An injury to an awīlum is repaid in kind, an eye for an eye and a bone for a bone (LH §§196–197), and he pays the highest fees: 10 shekels to a physician for an operation that saves his life (LH §215).
* Muškēnum. A free person of lesser standing. An injury to him is paid for in silver, a mina for an eye (LH §198), and his physician's fee is 5 shekels (LH §216). What set him apart is disputed. An older view made him a dependant of the Crown, bound to it by land or service. Kraus (1973) argued that the awīlum of the laws was a member of the leading families and the muškēnum the ordinary subject. Stol (1997) and Westbrook (2003) note that in letters the muškēnum is the private person as against the palace, and that awīlum is used in the laws both for any free person and for a man of rank. The ruleset takes the muškēnum as the ordinary free commoner and the awīlum as a household of the notable classes, and the difference between them as a scale of fines and fees. Nothing else in the simulation depends on it.
* Wardum, and for a woman amtum. A slave, the property of a household, a temple or the palace, bought and sold, inherited and pledged. An injury to a slave is paid to the owner at half the slave's value (LH §199). The legal forms are below.
* A person in debt service. A free person handed to a creditor to work off a debt, or sold for it, who by the Laws of Hammurabi goes free in the fourth year (LH §117). It is a status with a term, entered through a loan and left by time, by payment or by a royal edict (see Credit and debt).
* A citizen of a city. A person was a "son" of a named city or land, and the debt edicts freed people by it: the edict of Ammi-ṣaduqa releases the sons of Numḫia, Emutbal, Idamaraṣ, Uruk, Isin, Kisurra and Malgium who had been sold or pledged for debt, and no one else (Kraus 1984). A resident foreigner had his own word, ubārum, and his own clause in the laws (LE §41).
* A holder of land for service. The soldier, the "fisherman" who served as an auxiliary, and the tenant who owed the palace rent held their fields on terms the laws protect and restrict (LH §§26–41). It is a tenure more than a status and is described under Tenure, but it fixed a household's obligations as firmly as birth did.
* Consecrated women. A nadītum of the god Šamaš at Sippar entered a walled cloister as a girl, did not marry or bear children, and held property in her own name, which she leased, lent and left to an heir she adopted, often a younger nadītum (Harris 1975). At Ur the high priestess of Nanna, the entum, was a king's daughter or sister: En-ane-du, sister of Rim-Sin, was installed a few years before the period opens and held the office under him. These are the period's nearest equivalent of the cleric of the medieval sketches, and far fewer.

### Slavery

Slaves were a small part of the population and a normal part of a rich household. No count exists. Divisions of inheritance at Ur and Nippur list one to five slaves in households that also had a house, furniture and silver to divide, and most households had none. The sketch starts slaves at 5 to 10% of a town's people (estimate), fewer than in the Imperial Rome sketch by a wide margin.

* Sources. Children born to slave women in the house; captives of war; people bought from beyond the plain, with slaves from the northern mountains especially valued; and free people of the plain itself, sold by their families or by themselves in debt or famine.
* Marks. A slave wore a distinctive lock of hair, the abbuttum, and a barber who shaved it off without the owner's leave lost his hand (LH §226).
* Sale. A sale carried a warranty: the buyer could return a slave who fell ill with epilepsy within a month, and the seller answered for any claim on the slave (LH §§278–279). The Laws of Hammurabi value a slave at 20 shekels, the sum paid for one killed (LH §§116, 214, 252), which is also the commonest price in sales and about two and a half years of a hired man's pay (see Prices).
* Flight. Helping a slave of the palace or of a commoner to leave the city gate, or sheltering one, was punished with death, and a man who caught a runaway in the open country was paid 2 shekels (LH §§15–17).
* Family. A slave could marry a free woman, and the children were free (LH §175). The children a slave woman bore her owner were freed with their mother at his death (LH §171).
* Work. Slaves served in the house, ground flour, wove, and worked beside the family in its trade. An owner hired a slave out and took the wage. Slave gangs on farms, as in Roman Italy, are not found.
* Manumission. An owner freed a slave by a deed that "cleared the forehead", often adopting the slave as a child with the duty to feed and clothe the owner for life, so that freedom took effect at the owner's death (Westbrook 2003). It is the same pairing of a change of status with an obligation to the former owner as the freedman's days of work in the Imperial Rome sketch.
* The palace's captives. Prisoners of war were held and worked by the state. At Uruk, during the revolt that ends the period, a "house of prisoners" issued captives to grind flour and to serve households and temples, and kept accounts of them and of the flour (Seri 2013).

Debt service is described under Credit and debt. The law kept it apart from slavery, and a debt edict freed the debt servant and not the slave.

### Households

* Size. No census survives. Houses, inheritance texts and ration lists suggest a household of a married couple, their children, perhaps a widowed mother and a slave or two. The sketch starts at a mean of 5, range 2 to 10 (estimate).
* Residence. Sons brought their wives to the father's house. When he died the brothers often held the house and land undivided for some years and then divided them, so that neighbouring houses and parts of houses belonged to brothers and cousins (Diakonoff 1985; Stone 1981).
* Marriage. The groom's family paid a bride-price and the bride brought a dowry, which stayed hers and passed to her children (LH §§137–164). A man had one wife; if she bore no children he might take a second or a slave woman (LH §§144–148). No ages are recorded. The sketch borrows them from Babylonian contracts a thousand years later, in which brides were in their middle to late teens and grooms in their late twenties (Roth 1987).
* Inheritance. Sons divided the estate. In the south the eldest took an extra share; in the north the shares were equal. Daughters took their dowries, and a daughter who was a priestess kept a share for life (LH §§165–184). Adoption was common, to provide an heir, to provide for old age, and to pass property to an outsider.
* The dead stayed in the house. Families buried their dead in vaults and clay coffins under the floor and made them monthly offerings of food and water, in a room set aside as a chapel in the better houses (Woolley and Mallowan 1976).
* Home production. A household ground its own flour, baked its bread, and commonly brewed its beer and spun and wove its wool. Those tasks take hours that the simulation counts against the labour the household can offer.

### Occupations

The laws and the school lists of professions give the trades. Grouped by what the simulation does with them:

- on the land: the farm manager and ploughman, the ox-driver, the tenant cultivator, the gardener, the reaper hired for the harvest;
- with animals: the herdsman and his shepherds, the fattener of oxen, the fowler;
- on the water: the fisherman, the boatman, the hauler, the reed-cutter;
- food and drink: the alewife, the brewer, the miller, who is usually a woman at a quern, the cook and baker of an institution, the oil-presser;
- cloth and leather: the weaver, the fuller, the leatherworker;
- building and wares: the builder, the brickmaker, the carpenter, the reed-worker, the potter, the boat-builder;
- metal and stone: the smith, the goldsmith, the seal-cutter;
- trade: the merchant, his travelling agent, the innkeeper;
- services: the barber, the physician, the scribe, the diviner, the wet-nurse;
- the temple: its administrators, purifiers, singers, lamentation priests, doorkeepers, courtyard sweepers and brewers, whose offices were held in shares (see Temple offices);
- the Crown: soldiers, overseers, toll collectors, canal inspectors, land registrars, judges.

The large workshops of the Third Dynasty, in which thousands of women wove for the state, are not found in this period. Cloth was woven in households, in smaller workshops of the palace and temples, and for merchants who exported it. Sizes of establishments are estimates: a household workshop of 1 to 5; a temple or palace workshop of 10 to 50; a boat crew of 2 to 6; a farm under one plough team of 4 to 6 men.

### Working hours

* The day's hours follow daylight and the heat (see Calendar).
* Free days are a term of hire, three a month where the contract gives them.
* The farm year sets the demand for labour: heavy at the harvest in April and May and at the ploughing and sowing in autumn, light in high summer.
* The dead season of the fields, from July to September, is when the Crown called up labour for canals and walls and took its soldiers on campaign.

The days a person works are a result of the simulation, as in the other sketches.

### Wages

The law collections give tariffs, which are the starting values. Contracts show what was paid: the law's rate was the commonest single wage, and a man hired for a year got less by the day than one hired for a week.

- Hired man: 6 grains of silver a day from the new year to the end of the fifth month and 5 grains for the rest of the year (LH §273), the higher rate covering the harvest and the long days. In the Laws of Eshnunna, a shekel of silver and 60 qa of barley for a month (LE §11).
- Reaper: 20 qa of barley a day, or 12 grains; winnower: 10 qa (LE §§7–8).
- Farm manager and ploughman: 8 gur of barley a year. Ox-driver: 6 gur. Herdsman of cattle or sheep: 8 gur. Boatman: 6 gur (LH §§257, 258, 261, 239).
- Craftsmen by the day: the passage is damaged, and the rates that survive are 5 grains for two or three trades, a worker in cloth among them, and 4 grains for one more, with the builder's and others lost (LH §274; translations read the names of the trades differently). The surviving rates are below the hired man's, which may mean that a craftsman was fed by his employer.
- Builder: 2 shekels for each sar, 36 m², of house built (LH §228). Boatwright: 2 shekels for a boat of 60 gur, for building it in the older translation and for caulking it in later ones (LH §234).
- Physician: 10, 5 or 2 shekels for a major operation on a man of rank, a commoner or a slave (LH §§215–217).
- Digger: a school problem of the period sets the day's task for a man moving earth at 10 volume shekels, 3 m³, for a wage of 6 grains (YBC 4663, in Robson 1999, at second hand).
- In contracts of hire, the commonest wage is a shekel of silver or a gur of barley a month, which is the law's 6 grains or 10 qa a day; it is found from Rim-Sin's reign to the end of the dynasty of Babylon, and about a fifth of recorded wages are higher. Free men hired by the month average 8.6 shekels a year in silver, with a range of 4 to 16, and those hired by the year about 8. Men paid in barley, by the day or the month, average the equivalent of 15 to 16 gur a year: wages in barley ran higher than wages in silver at the norm of a shekel the gur, so workers took barley only at a premium. A slave hired out by the year brought the owner about 4 shekels, and a child about the same (Farber 2021).
- Reapers in contracts under Rim-Sin were paid 20 qa of barley a day, the rate of the Laws of Eshnunna, and others 12 or 15. A holding's harvest took ten to fifteen days (Farber 2021).
- Part of the wage, from a sixth to more than a half, was paid at the start of the hire, to the hired man or to whoever supplied him, and some contracts add a clothing allowance or food and drink (Farber 2021).

In the ruleset's base unit a hired man's day is 600 units in the first five months and 500 in the rest.

An inscription of Sin-iddinam of Larsa, two generations before the period, says that when he dredged the Tigris each man received a gur of barley, 2 qa of bread, 4 qa of beer and 2 shekels of oil (Frayne 1990, at second hand). The barley is five months' ration for a man and must be a payment for the whole job or a boast; the bread, beer and oil are plausible as a day's keep.

### Terms of hire

The period paid for work in more ways than the other sketches', and several of them use no silver.

- By the day, in silver or barley: reapers, diggers, casual labour.
- By the month or year, in barley or silver, with or without food: farm hands, herdsmen, boatmen, house servants.
- By ration: the dependants of the palace and temples, issued barley each month and oil and wool each year, by sex, age and rank. The three goods of the ration, barley, oil and clothing, are also what a brother owes a sister who is a priestess (LH §178).
- By a field: soldiers, and craftsmen and officers of the Crown, who held land in place of pay (see Tenure).
- By a share of offerings: holders of temple offices (see Temple offices).
- By a share of the crop: tenants, gardeners and partners in a field.
- By the excess over a quota: herdsmen, fishermen and the farmers of palace land, who owed a fixed return and kept the rest (see Contracts for a quota).
- By a loan: a creditor who had advanced barley or silver in the lean months was repaid in days of harvest work (see Credit and debt).
- As a pledge: a member of a debtor's family worked in the creditor's house in place of interest.
- As a slave: kept, not paid; a slave hired out earned a wage for the owner.
- As an apprentice: a craftsman took a child to bring up and teach his craft, and the child could not be reclaimed once taught (LH §§188–189).

### Institutional households

* The palace. The king's household at the capital held his family, the women of the palace with their servants, singers and weavers, the kitchen and stores, scribes, guards and craftsmen, all on rations. Larsa's palace is known from its outgoing business, not its household lists; the palace of Mari, which fell to Hammurabi in 1761, is the worked example of the household, with ration lists, letters and the building itself (Sasson 2015). The sketch starts a king's palace at 500 to 1,500 people on rations and a governor's residence at 30 to 100 (estimates).
* The temple of a city's god. At Ur the house of Nanna and his wife Ningal, with its stepped tower, its kitchens, storehouses and treasury, was the largest institution in the city. The gods were served two meals a day, and the food, drink, wool and silver that came in as offerings, rents and dues went out again to the temple's staff. Its regular servants held their posts in shares (see Temple offices), and beside them it kept herdsmen, farmers, boatmen and menials on rations (Charpin 1986; Van De Mieroop 1992). The sketch starts the temple's dependants at 3 to 5% of the city's people (estimate).
* The house of the high priestess. The entum of Nanna lived with her staff in a walled residence beside the temple, the giparu, which also held the shrine of Ningal and the tombs of her predecessors (Woolley and Mallowan 1976).
* The cloister. Sippar's cloister held a hundred or more nadītu women at a time, each with her own house inside its wall, with stewards, a gatekeeper and scribes; they are the creditors and landlords in much of Sippar's archive (Harris 1975; the number was not checked for this sketch). Ur had nothing like it.
* Garrisons. Forts on the borders and at river crossings held troops on rations beside those who held fields.
* Work gangs. Men called up or hired for a canal or a wall, under overseers of ten, fed from the stores of whoever ordered the work.
* The house of prisoners (see Slavery).

Schools were not institutions. A scribe taught pupils in his own house, and two houses at Ur held hundreds of school tablets (Woolley and Mallowan 1976; Charpin 1986).

## Classes

A class is a household's social standing. It governs the household's dwelling, consumption, make-up and ladder of wants, and it is separate from status. The period did not name its ranks as fifteenth-century England did, beyond the three standings of the laws, so the classes below are defined by how a household got its living: from an institution's rations, from land held for a share or for service, from a craft, from trade and office. All shares of households are estimates, and no source of the period allows them to be checked; the sketch gives them for Ur, with a capital and a village where they differ.

The classes, in order of precedence from lowest to highest:

- The destitute. Defined by the lack of an occupation or holding: widows and orphans without kin, the blind and lame, and debtors who have fled their creditors. Income: what kin and the temple give. Dwelling: a corner of a relative's house, a reed hut, or none. Share of households: about 3 to 5%.
- Dependants and labourers. People who live on the rations of the palace or a temple as porters, grinding women, weavers, boat haulers and menials, and people hired by the day, month or year. Income: a ration of 30 to 60 qa of barley a month with oil and wool, or 6 to 8 gur a year. Wealth: clothes, a quern, a few pots. Dependants: none. Dwelling: a room, a small house of 20 to 40 m², a reed hut at the edge of town, or quarters in the institution. Where: the back of the blocks, the edges of the town, beside the harbour. Share: 25 to 30% at Ur and 30 to 35% in a capital.
- Cultivators. Tenants on shares, farmers and gardeners of palace and temple land, smallholders with a few iku of their own, and fishermen. Income: their share of the crop, largely in kind. Wealth: a share in a plough team, a few sheep, tools. Dependants: the family; hired reapers at harvest. Dwelling: a village house of mud brick and reed with a yard. Where: villages along the canals, and the outer parts of a town within a walk of its fields. Share: 20 to 25% at Ur, almost none in a capital's centre, 70 to 80% in a village.
- Holders of service land. Soldiers and the Crown's craftsmen and minor officers, who hold a field, an orchard and a house from the palace in return for service. Income: the crop of about a bur of land, some 9 gur of barley a year after seed if the household works it, and less if it is let while the holder is away. Dependants: the family. Dwelling: the house that goes with the holding. Where: villages, forts and the towns of their district. Share: 5 to 10% at Ur and 10 to 20% in a fort.
- Craftsmen and small traders. Smiths, carpenters, potters, leatherworkers and weavers working on their own account, alewives, boatmen with a boat, and the lesser staff of the temple. Income: 6 to 15 shekels a year (estimate). Wealth: tools, stock, often the house. Dependants: an apprentice or a slave in a few. Dwelling: a house of 40 to 80 m², sometimes with a room opening on the street as a shop. Where: scattered through the residential quarters, with potters and smiths near the canals and the edges. Share: 20 to 25%.
- Notables. Merchants, holders of the larger temple offices, scribes, judges, overseers, contractors for herds and fisheries, and consecrated women with property. They are the awīlum of the laws. Income: from trade, office shares, rents and interest, tens of shekels a year. Wealth: a house, orchards and house plots, temple-office shares, slaves, silver from a few shekels to several minas, and the debts others owe them. Dependants: one to five slaves, and pledges working off debts. Dwelling: a courtyard house of 80 to 250 m² with a chapel and family vault. Where: the same streets as everyone else; the quarters of Ur mix large and small houses, with the temple's office-holders clustered near the temple. Share: 10 to 12%.
- The great. The king's family, the governor, the chief administrators of the temple, the high priestess, the overseer of the merchants, and the generals. Grades, from highest: royal; governor and high priestess; chief officers. Income: the produce of estates of tens of bur, gifts from the king, and the profits of office. Dependants: households of ten to several hundred. Dwelling: a palace or a residence of 300 m² and upwards; the high priestess's residence at Ur was about 75 m square (not checked for this sketch). Share: 1 to 2% at Ur and 3 to 4% in a capital.

The ruler is placed as in the other sketches: the palace is a corporate actor, the king's family a household of the great class at the royal grade, and the palace's people an institutional household kept by it.

Each class buys a different share of its barley, dates and oil, the rest coming from its own land, rations or shares (estimates): dependants on rations a tenth to a fifth; hired labourers and craftsmen a half to four-fifths; cultivators and holders of service land a tenth or less; notables a fifth to two-fifths; the great almost none.

Ladders of wants. A household meets its needs first and then climbs as far as its means go.

- The destitute and dependants: barley, beer, oil, a garment a year, fuel; then fish, onions and dates; then a better garment, sandals, a copper bowl.
- Cultivators and holders of service land: seed and the ox's fodder, the rent or the service, then the same needs; then sheep, a share in an ox, a bronze sickle and hoe; then a slave, a larger house, a wife for a son.
- Craftsmen and small traders: the same needs, then tools and stock, then the house they live in, then a slave or an apprentice.
- Notables: all the above in larger amounts, then meat, fine oil, linen and dyed wool, furniture of imported wood, silver rings and ornaments; then house plots, orchards, slaves, temple-office shares and loans, which are both wants and investments; then gifts to the temple and a well-built family vault.
- The great: all the above, then gold, lapis lazuli and carnelian, cedar, chariots and donkeys of quality, and building for the gods.

Silver that a household does not spend it lends, and the ruleset has to treat lending as the use of a surplus for the notable classes.

How class is fixed. A household's class is set by the occupation and tenure of its head, re-evaluated yearly. Birth mattered through what was inherited: a share of a house, an orchard, a temple office, a service holding that a son could take over. Movement ran in both directions.

- Downward by debt: a cultivator who pledged and lost his field became a tenant or a labourer, and one who could not pay gave a child into service.
- Upward by the palace: a man taken into the Crown's service received a holding, and a successful contractor or merchant bought house plots, orchards and temple offices.
- Sideways by division: each generation's sons divided the house and the office shares, and a family with many sons fell in means without changing its occupation.

Precedence and wealth diverge here as elsewhere: a holder of an old temple office with a small income stood above a richer boatman or alewife, and a soldier's holding gave security without wealth.

## Tenure

### Whose land

Land on the plain belonged to the palace, to the temples or to private families, and the three were worked in the same ways. What differed was who could sell it.

* Palace land was the largest block in the kingdom of Larsa, and larger after 1763, when Hammurabi took over Rim-Sin's estate and set officers to register and reassign it (Fiette 2018; Ellis 1976). It had three parts: land the palace kept and had farmed for a fixed return; land it gave out in holdings for service; and land it let.
* Temple land supported the god's offerings and staff. Some was farmed for the temple and some attached to its offices.
* Private land was "the father's house", inherited and divided among sons. In the north and centre of the plain, at Sippar, Kish, Nippur and Isin, most land sold was fields. At Ur and Larsa most was orchards: 15 of 24 land sales at Ur and 33 of 68 at Larsa, with fields a minority, and after Hammurabi's conquest sales of land in the south almost stop, two under him against 31 in Rim-Sin's last thirty years (Farber 2021). The sketch takes most southern arable as palace or temple land, held by private households on one of the tenures below, and most orchards and urban property as private.

### Kinds of tenure

* Service holding. A field, usually with an orchard and a house, held from the palace by a soldier, a fisherman-auxiliary, a craftsman or an officer in return for his service, the ilkum. The Laws of Hammurabi give its rules (LH §§26–41). The holder must serve in person: sending a hired substitute on the king's campaign costs him his life, and his holding goes to the man who reports him, or in the older translation to the substitute. If he is captured, the holding goes to another who performs the service, and returns to him if he comes back; his son may take it over, and if the son is a child a third is left to the mother to raise him. A holder who abandons it for three years loses it to whoever has worked it. He cannot sell it, give it to his wife or daughter, or pledge it for a debt, and a buyer loses his silver. Only what he has bought with his own means is his to dispose of. A priestess, a merchant or another who holds such land may sell it, and the buyer takes on the service. A soldier's holding was commonly a bur, about 6.5 ha, and an officer's or a craftsman's two or more (estimate from the letters to Šamaš-ḫāzir; Kraus 1968; Fiette 2018; the figures were not checked for this sketch). Holdings were granted, confirmed and taken away by sealed order from Babylon, and the letters are full of disputes over them. The system was not Hammurabi's: he kept the holdings Rim-Sin had set up in the kingdom of Larsa a generation earlier and put his own officers over them (Farber 2021).
* Tenancy of palace land for a fixed return. A farmer, the iššakkum, worked a stretch of the palace's own land with its ploughs and oxen and owed a set quantity of barley, the biltum. Those who owed it are named beside the soldier and the fisherman as holders whose land cannot be sold (LH §§36–38). See Contracts for a quota.
* Lease for a share. A field let for one to three years for a third of the crop, or for half where the owner supplied seed and oxen (LH §46). The tenant bore the work and, under the third, the seed.
* Lease for a fixed rent in barley, set at so many gur to the bur: about 18 in leases of northern Babylonia in the period, and 6 to 8 a century later (Farber 2021). Once the rent was paid the tenant bore the risk of the harvest: if a storm then flooded the field, the loss was his (LH §45).
* Lease to open new land. A tenant who took waste land to bring into cultivation had it for three years on easy terms, and owed 10 gur to the bur if he left it waste (LH §44).
* Orchard lease. A gardener tended an owner's palms for a third of the dates (LH §64), or planted a new orchard and took half the land in the fifth year (LH §60).
* Partnership. Two or more households put land, oxen, seed and labour together and divided the crop by what each had put in.
* Private ownership of orchards, house plots and houses, sold by deed before witnesses, measured in sar, with the neighbours on each side named.
* Pledge. A field, orchard, house or person handed to a creditor, who had its use in place of interest until the debt was paid (see Credit and debt).

The ruleset keeps tenure and status separate, as the other sketches do. The service holding is the tenure they lack: land that is a wage, that the holder cannot sell or pledge, and that the Crown reassigns.

### Contracts for a quota

The palace and the temples did not run most of their own production. They handed the means of it to a contractor who owed a fixed return, kept what he made above it, and owed the shortfall as a debt. It is the form the period put in place of the directly managed estates of the Third Dynasty (Renger 2000; Stol 1982).

* Herds. The owner counted a flock out to a herdsman at the spring plucking and counted it back a year later. The herdsman owed a set number of lambs for each hundred ewes, a set weight of wool for each sheep, and ghee and cheese from cows, and was allowed a set number of deaths against the skins. The Laws of Hammurabi pay him 8 gur a year, make him replace animals lost through his neglect, and clear him by oath of losses to a lion or an epidemic (LH §§261–267). Records from Larsa expect 80 lambs from each hundred ewes, allow the loss of 15 ewes in a hundred, and ask 2 minas of wool a sheep (Postgate 1975, at second hand), and the sketch starts there, with the excess the herdsman's.
* Fields. The iššakkum owed barley by the bur, whatever the harvest. The sketch starts the quota at half the starting yield, 10 gur to the bur (estimate).
* Orchards, fisheries and fowling grounds, on the same footing, for dates, fish and birds.
* Sale. What the palace received in kind it did not issue as rations it handed to merchants to sell (see The palace and its merchants).

A shortfall was carried forward as arrears, and arrears grew. They are one of the two kinds of debt that a royal edict cancelled.

In the simulation a quota contract is an establishment run by a household with another actor's capital, with a fixed yearly due in kind to that actor in place of wages or rent. It differs from a lease for a fixed rent in that the capital, a flock or a plough team, is the owner's and has to be returned in number.

### Temple offices

The regular services of a temple were property. An office, such as purifier, brewer, cook, doorkeeper or sweeper of the courtyard, was held for a stated number of days or months in the year. On those days the holder performed the service, or paid someone to, and received a portion of the meat, bread, beer and wool that came from the god's table, and in some cases the use of a field. A share could be sold for silver, exchanged, pledged, left to sons and divided among them, and the archives of the houses nearest the temple at Ur are largely the papers of families who held and traded such shares (Charpin 1986; Van De Mieroop 1992). At Nippur shares of offices are divided in the same documents as shares of houses (Stone 1987).

In the simulation a temple office is a right to a share of a corporate actor's outgoings, measured in days of the year, with a duty of service attached, held and transferred like a parcel.

### Houses and house plots

Urban property was private and changed hands freely. With the loan, the sale of a house or part of one is the commonest deed in the archives of Ur, Larsa, Nippur and Sippar. The figures below are from Farber (2021), who collects 374 sales of houses and plots from the whole plain between 2000 and 1600.

* What a deed states. The kind of property, its area in sar and sixtieths, the neighbours on each side, the price in silver, and an oath not to reopen the sale. The kinds are a built house, which is roofed and in repair; a ruined house; and bare ground. The area of a built house is its roofed floor, measured inside the walls, so a house covered more ground than its deed says.
* Size. Most sales are of parts of houses. The 196 built properties sold average 1 sar, 36 m², and 68 of them are half a sar, 18 m², or less: a room or part of a room, passing between brothers, cousins and neighbours. At Ur the mean is 0.6 sar, about 21 m².
* Price. A built house averaged 24 shekels the sar over the whole plain and period, with a range from under 1 to 120. Bare ground averaged 10 to 13 and a ruin 5, since a ruin has to be cleared before it can be built on. Small parcels cost more by area than large ones.
* Place. Ur was the dearest town on the plain, at 39 shekels the sar for a built house, 23 for bare ground and 14 for a ruin. Larsa, the capital, averaged 24, and Kutalla, the small town near it, 9.
* Time. Prices fell through the period. At Ur a built house cost 25 to 31 shekels the sar under Warad-Sin and in Rim-Sin's first thirty years, less than half of what it had fetched in the half-century before, and almost no sales survive from Ur after 1793. At Larsa it cost 30 shekels the sar in Rim-Sin's first thirty years, 13 in his last thirty, and 8 in two sales under Samsu-iluna. Nippur, Isin and Sippar show the same fall.
* Buyers. A few families bought steadily. One man of Larsa appears as the buyer in six sales of houses and ten of orchards under Rim-Sin, and five deeds from his archive and another's are read as sales forced by debt (see Remission by royal edict).

A check against wages. A room of half a sar at Ur at 30 shekels the sar costs 15 shekels, nearly two years of a hired man's pay. A house of 2 sar of roofed floor at the plain's mean price costs 48 shekels, six years' pay and the price of two slaves, and at Larsa's prices of the 1750s less than half that. Houses were inherited far more often than they were bought whole, and what was bought was the room that made a divided house workable again.

In the simulation a house is a parcel that can be divided into separately owned parts and joined again, with a price that depends on its state and its town. The starting price is 24 shekels a sar of roofed floor, 432,000 base units for 36 m², and half that for bare ground. It is the mean of four centuries. The fall in prices within the period is a result to look for in a run, not a value to set.

### House rents

* How common. Renting was the exception. Farber (2021) has 110 rentals against 374 sales, 66 of them from Sippar and 8 from Ur, nearly all from Rim-Sin's and Hammurabi's reigns and later, and judges that most people owned the house they lived in. A lease ran for a year, and the tablet was worth nothing once it ended, so rentals are under-counted. The sketch starts the share of households that rent at 10 to 15% in Ur and 20% in a capital (estimates).
* The rent. A whole house let for 1.7 shekels a year on average, with a range of 0.1 to 9. In the kingdom of Larsa under Rim-Sin the mean of 12 rentals is 1.6 shekels; under Hammurabi it is 2.0, and in Samsu-iluna's first eleven years 1.2. A wing of a house let for about half a shekel, and single contracts let an upper room for two-thirds of a shekel and one room for less than half (Farber 2021).
* Terms. Rent was stated in silver, less often in barley. About half was paid when the tenant moved in and the rest later in the year, and a few landlords took the whole in advance. Clauses that make the tenant plaster the roof and strengthen the foot of the walls become common only in the century after the period (Farber 2021).
* Landlords and tenants. At Sippar the consecrated women of the cloister were the landlords in more than half the rentals, some owning two or more houses, and their houses let for more, about 2.8 shekels, with food and drink owed to them on the three festivals of Šamaš. Other landlords were a judge, army officers and the temple of Šamaš. Tenants ran from an overseer of the merchants and a governor to a scribe and a singer (Farber 2021).

A check. A year's rent of 1.7 shekels is about a fifth of a hired man's yearly pay and a month and a half of the law's daily wage. A house of 1½ sar bought at 24 shekels the sar and let at 1.7 shekels returns under 5% a year, against a fifth on silver lent, so houses were held to live in and to settle heirs, and silver went into loans (derived from the figures above).

In the ruleset's base unit the starting rent of a whole house is 30,600 units a year, and of a room a quarter of that.

## Credit and debt

Debt is to this ruleset what the price of bread is to the High Medieval France sketch: the channel through which a bad year reaches a household, and the thing rulers acted on. The loan contract is the commonest document of the period.

### Loans

* Lenders. Merchants, holders of temple offices, consecrated women, officials, and neighbours with barley to spare. The temples lent in the god's name: Šamaš at Sippar and Nanna at Ur appear as creditors, with the temple's officers acting for them (Harris 1975; Van De Mieroop 1992).
* What was lent. Silver or barley, less often dates, sesame, wool or bricks. A loan stayed in the good it was made in.
* Interest. A fifth on silver, 36 grains on the shekel, and a third on barley, 100 qa on the gur (LE §18A; LH, in the damaged section after §65). A lender who took more lost what he had lent. The rate was charged on the loan, not by the year: most loans ran for the few months to the harvest and paid the full fifth or third at the end of them, and a barley loan might run for as little as a month (Van De Mieroop 2002, at second hand through Farber 2021; the point is disputed, and others read the rates as yearly). A measure of barley borrowed in February and repaid in May at a third is interest at well over 100% a year.
* Term. Barley loans fell due at the harvest, on the threshing floor, commonly in the third month. Silver loans named a month.
* Failure of the crop. A debtor whose field was flooded or parched did not pay that year: he "washed his tablet" and owed no interest for the year (LH §48).
* Payment in another good. A debtor without silver or barley could pay in whatever he had, before witnesses, at the king's rates (LH, in the damaged section).
* Kinds. Beside the plain loan at interest the contracts distinguish a loan without interest unless it ran past its date, usual between kin and neighbours; a loan from a temple to a sick or poor man, to be repaid "when he is well"; a loan to be repaid in reapers at the harvest, by which a landholder bought labour in advance; a loan against a pledge whose use stood for the interest; and loans for trade, below (Skaist 1994, not checked for this sketch).
* The record. A loan was written on a sealed tablet before witnesses, and paying it was "breaking the tablet".

Starting values for the simulation, all estimates, since no source counts borrowers: in an ordinary year a fifth of cultivator and labourer households borrow barley before the harvest, on average a gur; in a year when the harvest is a third short, half of them do.

### Pledge, distraint and debt service

* Security. A lender took a pledge: the coming crop of a field (LH §§49–50), an orchard, a house, a slave, or a member of the debtor's family, who lived and worked in the lender's house.
* Distraint. A creditor who was not paid could seize a member of the debtor's household to force payment. If he seized without a claim he paid a third of a mina, and if the person seized died of blows or ill-treatment in his house he paid with his own son's life for a son and a third of a mina for a slave, and lost the debt (LH §§114–116). He could not help himself to the debtor's barley (LH §113).
* Debt service. A man overcome by debt sold or handed over his wife, his son or his daughter. They served in the house of the buyer or creditor for three years and went free in the fourth (LH §117). A slave handed over on the same terms could be sold on (LH §118).
* Sale. A debtor sold what could be sold: slaves, orchards, house plots, the house. A man who sold his house in hardship kept the right to buy it back when the buyer sold (LE §39).
* What could not be taken. A service holding could not be pledged or seized (LH §38), so a soldier's field was safe from his creditors and a poor security for them.
* Flight. A debtor with nothing left ran, to another town or to the steppe.

In the simulation the design's rule for a household in deficit, arrears and then eviction or leaving, gains steps: the household borrows from a lender within its reach; pledges in a set order, crop, then orchard or house, then the labour of a member; forfeits the pledge on default; gives a member into service for a term; and leaves when nothing remains. Each step moves labour or property from one household to another, and a run should report how many households stand at each.

### Remission by royal edict

Kings cancelled debts. The act was called mīšarum, "setting straight", or andurārum, a return to an earlier state, and a king proclaimed one on coming to the throne and again when he judged it needed. Three of Rim-Sin's are established, in or before his twenty-fifth, thirty-fourth and forty-first years, about 1798, 1789 and 1782, and court records go on citing the first for four to six years after it. Hammurabi proclaimed one for the south after he took Larsa in 1763. Samsu-iluna proclaimed one at his accession in 1749, for which his second year is named, a second eight years later, and two more after the period, in his seventeenth and twenty-eighth years (Charpin 2000 and 2004, at second hand, through Farber 2021). That is six in the south in the sixty years before the revolt, one in ten years, at dates no lender could foresee.

The one edict that survives nearly whole is Ammi-ṣaduqa's, of 1646, a century after the period (Kraus 1984). Its provisions are summarised here as they are generally reported; of these only the cancelling of loans, the clauses on alewives and the list of cities were checked, at second hand.

- Arrears owed to the palace by its farmers, herdsmen and other contractors are remitted, and the collectors may not press for them.
- Arrears owed by the merchants for goods of the palace they had taken to sell are remitted.
- Loans of barley or silver at interest are void: "because the king has set things straight for the land, the tablet is broken".
- Loans for a trading journey, partnerships and advances for the purchase of goods are not cancelled.
- A loan disguised as a sale or a deposit is treated as a loan.
- A creditor who has collected since a stated date must give back what he took, and one who refuses dies.
- The alewives' dues to the palace are remitted, and an alewife may not collect what her customers owe her for beer and barley.
- Free people of the named cities and lands who sold or pledged themselves or their families for debt go free. Slaves born in the house or bought as slaves do not.
- Officers who have pressed soldiers into working their harvests are punished.

The edicts of Rim-Sin reached property as well. Families at Larsa and Kutalla reclaimed orchards and houses they had sold, or were paid a further sum to confirm the sale, and later deeds state that they were made "after the king's decree", so as to stand outside it (Charpin 1980; Kraus 1984).

Lenders adjusted. They wrote loans as partnerships or sales, dated deeds after an edict, and went on lending, because the edict cancelled the past and promised nothing about the future.

In the simulation an edict is an act of the ruler. The starting rule: one at each accession, and one whenever the share of households with a member in debt service or with a pledge forfeited passes a threshold, started at a tenth, and not less than seven years after the last (estimate). Its effects are parameters: which loans are void, whether arrears to the palace are remitted, whether people in debt service go free, whether sales made in distress since the last edict are reversed, and who is exempt. Its cost falls on the lending households and on the palace's own receipts.

### Partnerships and loans for trade

* A merchant gave silver or goods to a travelling agent, who kept an account, returned the capital and divided the profit. An agent who made a loss on a venture repaid the capital, and one robbed on the road swore to it and was free (LH §§102–103). Later translations add that an agent who found no profit where he went repaid double what he took (LH §101); the older one reads the paragraph differently.
* Partners pooled silver and divided profit and loss equally "before the god" (LH, in the damaged section).
* For the voyage to Dilmun investors at Ur advanced silver, garments and oil to a merchant who sailed, against a fixed return in copper on his safe arrival, and the contracts state that the investor will not share in losses (Oppenheim 1954; Leemans 1960).

These loans were the ones an edict left standing, and they are a feature of trade through a gateway, not of a household's subsistence.

## Taxation and transfers

Every levy is written as who gives what to whom, on what base, at what rate, when, and how it is collected. Rates are the weak point of the evidence: the documents name the dues and record payments, and seldom state the rule. Most of the rates below are estimates and say so.

### The palace's revenues

The palace was a landlord and an owner of herds before it was a taxing power, and most of what it received came as the return on its own property, in kind.

* The return on palace land. The palace's farmers give it barley, at a quota for each bur, at the harvest, delivered to its granaries under its overseers (see Contracts for a quota).
* The return on herds, orchards, fisheries and fowling grounds. Herdsmen, gardeners and fishing crews give wool, lambs, ghee, dates, fish and birds, at a quota, once a year: wool at the spring plucking, dates in autumn.
* A share of the crop from other land held of the palace, called miksum in the south and šibšum in the north (Ellis 1976). The cultivator gives the palace a share of his barley on the threshing floor, assessed by its officers. The rate is not established; the sketch starts it at a third, a landlord's share (estimate).
* Tolls. A boat passing a toll station, and goods landed at a town's quay, pay the palace's toll collector a share of the cargo. The rate is not established for the south; the sketch starts it at a tenth of the cargo's value, the rate of the temple's tithe on the same trade (estimate).
* A yearly payment from office-holders. Mayors, temple administrators, overseers of merchants and other holders of office under the king give him silver once a year, the igisûm, as a charge on the office. The sketch starts it at 1 to 10 shekels by office (estimate).
* A levy on a community or on herd owners, the nēmettum, of a set number of sheep or cattle or a set quantity of barley, divided among them by their own headmen.
* The alewives' due. Each alewife gives the palace barley or silver yearly for her trade; the edict of Ammi-ṣaduqa remits its arrears.
* Service, and silver in place of it (see Labour owed to the Crown).
* The proceeds of what it sells through the merchants (see the next section).
* Fines, confiscations, gifts from other kings and plunder. Hammurabi's wars of 1764 to 1759 brought him the treasuries of Larsa, Ešnunna and Mari.

The palace spent on the rations of its household and workers, on its troops in the field, on gifts to other kings and to its own servants, on metal, timber and stone bought from abroad, and above all on building: temples, walls and canals, which are what the year names record.

### The palace and its merchants

The palace took in barley, wool, dates, fish, garlic and sesame, and needed silver, for metal and timber from abroad and for gifts. It turned one into the other through the merchants. The account below follows Stol (1982) and Renger (2000) as they are generally reported, and its details were not checked for this sketch. What was checked, in Farber (2021), is that the palace at Larsa under Hammurabi and Samsu-iluna turned its goods into silver in this way; that the overseer of the merchants of Larsa in those years reckoned dates at 2 gur to the shekel in text after text; and the outline for wool a century later: wool came in to the palace, the palace gave it to intermediaries, they sold it on credit, the buyers paid, and the intermediaries paid the palace in silver.

* The merchants of each town formed a body, called the kārum after the quay where they traded, under an overseer of merchants who answered to the palace for them.
* The palace's officers handed the overseer its surplus goods, valued in silver at a stated rate. He divided them among the merchants, who owed the silver at a stated date. After 1763 the silver of Larsa's merchants went to Babylon, and letters of Hammurabi summon the overseers to bring it and their arrears (Frankena 1966).
* The merchants sold the goods for what they could get, to households, to each other and abroad, and kept the difference. If the goods would not sell at the palace's valuation, or spoiled, the merchants still owed the silver.
* The share paid at once and the date for the rest differ from text to text, and the sketch starts with nothing paid down and the whole due in a year (estimate).
* What they could not pay stood as arrears, and the edicts remitted it.
* The same men advanced silver to the palace against taxes they then collected, lent to cultivators, and traded on their own account.

In the simulation the palace does not sell on a market. It passes a stock of goods each year to a body of households at a price it sets, as a debt, and the members resell. The arrangement has the shape of the tax farm of the other sketches, a fixed sum owed for a right whose yield is uncertain, but what is farmed is the sale of goods and not the collection of a levy.

### Trade with the Gulf

Ur was the plain's port on the Gulf. Its seafaring merchants, the "goers to Dilmun", sailed to Dilmun, the island of Bahrain, about 750 km down the Gulf by sea (estimate), where the copper of Oman and goods from further east were sold (Oppenheim 1954; Leemans 1960).

* What went out: silver, woollen garments and sesame oil.
* What came back: copper above all, with carnelian and other stones, ivory, pearls and rare woods.
* Scale. One tablet from Ur records a consignment of copper by the weight of Dilmun, a damaged figure of 13,100 minas or more, and restates it as 611 talents and 6⅔ minas by the weight of Ur, about 18 t. The two agree if the first was 13,750 and the mina of Dilmun 2⅔ of Ur's (UET 5 796, at second hand, from a summary of a study of the Dilmun weights). At 3 minas to the shekel that is more than 200 minas of silver.
* Finance. Voyages were paid for by investors (see Partnerships and loans for trade).
* Dues. Under the early kings of Larsa, before the period, returning merchants gave the temple of Ningal a tithe of their cargo and offerings of silver. In Rim-Sin's reign the palace was a party to the trade and took its own share (Oppenheim 1954 and Van De Mieroop 1992, not checked for this sketch).
* The best-known trader is Ea-nāṣir, whose dated tablets fall in Rim-Sin's eleventh and nineteenth years, about 1812 and 1804, and whose house is identified as No. 1 Old Street. He bought copper in Dilmun, and importing it for the palace was the larger part of his business (Leemans 1960, at second hand). The letters found in his house are from partners and customers, several of them complaining of bad copper and of silver paid and nothing delivered (UET 5 81 is the fullest).
* Decline. The trade is not attested at Ur after Rim-Sin, and from the middle of the eighteenth century copper reached Babylonia from the north-west, where the texts first name the copper of Alašiya, Cyprus (Leemans 1960; Potts 1990).

The other gateways were up the rivers. Timber, bitumen, wine, millstones and tin relayed from the east came down the Euphrates from Mari and Emar; tin and silver came from Elam through Susa, and from Assur, whose merchants carried tin and textiles on to Anatolia and brought silver back. The plain paid for all of it in cloth, barley, oil and dates, and in silver it had earned abroad.

In the simulation these are gateways to the outside world, each with its goods, prices and season. The Gulf gateway is a sea leg of months for the round trip, with a capacity set by the ships and the merchants at work. Every kilogram of metal in the city has come through one of them.

### The temple's revenues

* The return on the temple's fields, herds and orchards, by the same contracts as the palace's.
* Regular offerings. The king, the city's officers, fishermen, gardeners and herdsmen give the god set quantities of barley, flour, beer, sheep, dates, fish and oil each day or month, as an endowment the king establishes and confirms.
* The tithe. A trader back from a voyage gives the temple a tenth of what he brought, or a gift in its place.
* Gifts and vows: silver, vessels, ornaments, models of ships, slaves.
* Interest on what the temple lends.

What comes in goes onto the god's table and from there to the holders of the temple's offices and its staff. The simulation treats the temple as an institutional household whose consumption is redistributed: the offering is demand, and the portions are the income of the households that hold its offices.

### Labour owed to the Crown

* Service for a holding. The holder of a service field owes the service it was given for: the soldier his campaign and his turn of guard, the craftsman his work. See Tenure and Military service.
* The basket. Ordinary free men owed labour on public works, named after the basket in which earth is carried, the tupšikkum: digging and clearing canals, raising levees, moulding bricks, building walls (Stol 1995, not checked for this sketch). They were called up by district through the mayor and elders, worked in gangs of ten under an overseer, and were fed while they worked.
* Canal upkeep fell on those the canal served. Hammurabi writes to his governor at Larsa: call out the men who hold fields along the Damanum canal to clear it, and let them finish within the month (King 1898–1900, no. 71, at second hand).
* Commutation. A man could send a hired substitute for the basket or pay silver in place of it, and merchants and others with service holdings commonly paid silver.
* The amount owed is not established. The sketch starts at 20 days a year for each adult man of a cultivator or labourer household, taken in the dead season from July to September, and a call-up of a month one year in five for a royal work (estimates).

The ruleset expresses the first as a condition of a tenure, and the second and third as a labour levy, as in the other sketches, with the base of the third the land a canal serves.

### Private transfers

* Marriage: a bride-price from the groom's family to the bride's father, and a dowry from the bride's family that stays her own.
* Death: division of the estate among sons, with the eldest's extra share in the south; the dowry to a woman's children; the support of a widow from her husband's estate.
* Support: an adopted son or freed slave feeds and clothes the adopter for life; brothers support a sister who is a priestess from her share (LH §178).
* The dead: monthly offerings of food and drink at the family's graves.
* Gifts to the gods.

The ruleset expresses the division at death as the bequest rule of the Late Medieval England sketch, with the house itself divided (see Settlements and their growth).

### Corporate actors and their offices

A town such as Ur has:

- the palace, present through its officers: a governor or the governor's deputy; the registrar of land, who keeps the record of holdings; the canal inspector; the toll collector at the quay; collectors of dues; overseers of troops and of work gangs; and royal judges;
- the temple of the city's god, with a chief administrator, stewards and treasurers, the holders of its offices, and the managers of its herds and fields; at Ur also the house of the high priestess;
- lesser temples and street chapels, kept by a priest or by the neighbours;
- the city: a mayor, the elders, and the assembly of its free men, which sat as a court and witnessed sales. It allotted the basket and answered to the palace for the town. The mayor's term was short, a year in some towns (Harris 1975). No accounts of a city survive, and it may have had little revenue of its own;
- the wards, each of which could be held to account for what happened in it: the laws make the ward warn the owner of an ox that gores or a wall about to fall, after which he pays for what it does (LE §§54–58; LH §251);
- the kārum, the merchants' body under its overseer, which judged commercial disputes and dealt with the palace for its members;
- judges, sitting at the temple gate, where oaths were taken before the god's emblem.

A capital adds the king's palace with its household, treasury and stores; the commanders of the army; and the envoys and merchants of other kingdoms.

Each kind of actor has a rule for its surplus and its deficit. The starting rules are estimates.

- The palace feeds its household and workers first, then its troops, then buys from abroad, then builds. In deficit it stops building, then presses its contractors and merchants for arrears, and when those cannot be collected it remits them by edict and starts again.
- A temple feeds the god and its staff, keeps its buildings, and lends what is left. In deficit it cuts the lesser offerings and turns to the king, who is its builder and patron.
- The city and the wards hold nothing and spend nothing; what they owe they raise in labour.
- The kārum pays the palace what its members owe and carries their arrears.

## Settlements and their growth

A settlement on the plain existed because water reached it, and its standing was what a king had put there: a wall, a temple with offerings, a quay with a merchants' body, a governor. No town held a charter, bought its liberties or governed itself against its lord, as the towns of the medieval sketches did. A settlement rose by the king's acts and fell when its water failed or an army came, and the ruleset has to express both.

### Who decided

* The king. He dug the canals that made land and towns possible, and named years for them. He built and rebuilt city walls and founded forts called after himself. He rebuilt temples, stamping the bricks with his name, and endowed their offerings. He moved people: royal inscriptions speak of gathering scattered people and settling them, and of carrying off the people of defeated towns. And he destroyed: Samsu-iluna's eleventh year is named for pulling down the walls of Ur and Uruk.
* The Crown's land officers. When a canal opened new land, or a conquest brought an old estate into the king's hands, registrars measured it and gave it out in holdings by sealed order: so many bur to each soldier and craftsman, a stretch to each farmer of the palace. A village of servicemen along a canal was made in that way, by allotment (Fiette 2018).
* The river. A branch that silted up or shifted, and salt that crept into over-watered land, decided which settlements were left without a living, over years or in a season.
* The temple. Its precinct was the oldest and largest fixed thing in a town, and it did not move. The households that held its offices lived beside it for generations.
* Households. Inside a town there was no planner. A house passed to several sons, who walled it into parts, sold rooms to each other and to neighbours, bought the next house and knocked through, and built on any empty plot. Streets were what was left between houses: narrow, unpaved, bent, with dead-end alleys reaching the houses inside a block. A mud-brick house lasts a few generations; it was then levelled and rebuilt on its own stump, while rubbish raised the street outside, so that old houses came to be entered down steps (Woolley and Mallowan 1976; Stone 1987).
* The ward. Neighbours could require an owner to deal with a wall about to fall, through the ward, and he was liable once warned (LE §58). The laws make the builder answer with his life or his goods for a house that collapses (LH §§229–233).
* Merchants. The quay was where a town met the outside, and the merchants' body grew up around it, in some towns as a district of its own outside the wall, as at Sippar (Harris 1975).
* Creditors. A family with silver gathered house plots, orchards and office shares from its debtors, one small deed at a time, until an edict undid some of it.

A planned town was the exception and the king's work. Haradum, on the middle Euphrates, was a walled square about 150 m on a side, with a gate, straight streets crossing at right angles, two temples, no palace, and houses along the streets. Its dated tablets run from 1724 to 1629, so it was laid out at about the end of the period or just after it (Kepinski-Lecomte 1992, at second hand). It is the nearest example of the foundation mechanism of the other sketches: an outpost on a trade route, laid out at once, and abandoned within about a century.

### Stages of standing

A settlement's standing is the set of things it has. None was reached by size alone, and each was given, and could be taken away, by a king.

- Hamlet. A few households of cultivators, gardeners or fishermen on a canal, on palace, temple or private land.
- Village. A settlement with a mayor and elders, who answer to the Crown for its labour and its dues and settle its disputes.
- Walled town. A town to which a king has given a wall and gates, or a fort he has founded with a garrison.
- Seat of a god. A town whose temple receives regular offerings endowed by the king, with a body of office-holders living on them.
- Port. A town with a quay, a toll station and a merchants' body recognised by the palace, through which the palace's goods are sold.
- Governor's seat. A town from which a district is administered, with a residence, a registrar of land and royal judges.
- Capital. The seat of kingship, which conquest moved: from Isin to Larsa about 1793, and from Larsa to Babylon in 1763.
- Privileged cult city. Nippur, the seat of the chief god Enlil, was freed of dues and military service by kings of Isin more than a century before the period (Frayne 1990). It is the nearest the period comes to a town holding rights against the Crown, and it was a king's gift.

Ur in the period is a walled town, the seat of a god and a port, and not a capital or a governor's seat.

A settlement moved down more abruptly than it moved up. A wall pulled down, a quay with no ships, offerings that no king maintained and a canal that no one cleared are each the loss of a standing. When the water went, everything went: the households that held the offices of the temples of Uruk and Ur are found a generation later in the towns of the north, to which they had carried their cults (Charpin 1986).

### Conflicting interests

* Upstream against downstream. Every town on a canal depended on those above it to let the water through, and a king who held the head of a river branch held the towns below. Kings dammed and diverted rivers against their enemies.
* The palace against its own creditors and contractors. The palace needed merchants and lenders to turn its goods into silver and keep its cultivators in seed, and ruined them from time to time by edict to keep its soldiers and farmers on the land.
* Officers against servicemen. An officer who took a soldier's goods, wronged him, hired him out, gave him up to a powerful man in a lawsuit or took what the king had given him was put to death (LH §34, damaged, in the reading of later translations), which shows what was done.
* The conqueror against the conquered. Hammurabi kept Larsa's administration and its merchants and drew its silver to Babylon. Twenty years later the south rose under a man who took the name Rim-Sin.
* Heirs against each other. Each division made smaller houses and smaller shares of offices, and the family's standing depended on buying back what division had scattered.
* Shepherds against cultivators. Flocks grazed the fallow and the stubble by right and the growing crop by trespass (LH §§57–58).
* Palace against temple. Kings placed their daughters and sisters at the head of the great temples and took over revenues, such as the dues of the Gulf trade, that the temple had once had.

## Military service

Armies of the period were raised from men who held land for it, with levies and allies beside them, and were not paid in silver.

* Servicemen. The soldier, the rēdûm, and the auxiliary called the fisherman, the bā'irum, each held a field, an orchard and a house in return for going on the king's campaign and standing guard (see Tenure). They were grouped in tens under an overseer and in companies under a captain, with a general over them.
* The campaign. Armies marched after the harvest, in the summer and autumn, and a campaign kept a man from his field for some months, during which his family worked it or it was let. On campaign he was fed from the king's stores.
* Capture. A soldier taken prisoner and ransomed by a merchant repaid the ransom if he had the means. If he had not, the temple of his town paid, and failing that the palace. His field, orchard and house could not be sold to ransom him (LH §32).
* Substitutes. The law forbids them on pain of death (LH §26); the letters show them hired all the same.
* The general levy. In a crisis the king called up free men beyond the servicemen. At Mari the palace counted and enrolled the men of each district for the purpose, and the letters speak of armies of ten, twenty and thirty thousand, figures that cannot be checked (Sasson 2015). It is the census and the general summons of the other sketches.
* Allies. Kings lent each other contingents of thousands, who had to be fed by their host.
* Garrisons. Forts held troops on rations, some of them men doing a turn of service from their holdings.
* Boats and donkeys were taken for the army's transport, with their crews and drivers.
* Walls. A town's wall was the king's to build and its people's to man. Larsa held out against Hammurabi for several months in 1763.

The ruleset expresses the servicemen as a tenure with a condition of service, the general levy as a military levy with commutation, as in the High Medieval France sketch, and the taking of boats as requisition. A soldier's absence takes his labour from his household for the season, and a soldier's capture or death puts his holding in question.

## Water and public works

### Canals and their upkeep

* Silt. The Euphrates carries a heavy load of silt and drops it where the water slows, in the canals. A canal that is not dug out each year carries less the next, and in a few years nothing.
* The work norm. A man moving earth was set 3 m³ a day (see Wages).
* The burden, as an estimate. A secondary canal 3 m wide that takes 0.3 m of silt a year needs 900 m³ dug from each kilometre, 300 man-days. A canal of 10 km serving 2,000 ha, about 300 holdings of a bur, needs 3,000 man-days a year, ten for each holding, before its users' share of the primary canal and the levees. The starting value of 20 days a year for each cultivator (see Labour owed to the Crown) is built from this.
* Who did it. Those who held land on a canal cleared it, called out by the Crown's officers. A canal inspector, the gugallum, saw to the turns of water and the state of the banks. An archive from Larsa of about 1890, before the period, is the papers of an official who organised such work: counts of men, volumes of earth and issues of food (Walters 1970, not checked for this sketch).
* Head works. The weirs and regulators on the river branches, of reed bundles and earth and, in the king's works, of baked brick and bitumen, were built and rebuilt by the palace.
* Levees. Each holder kept the bank along his own field. One whose neglect let the water through paid for the grain it destroyed, and if he could not pay, he and his goods were sold and the proceeds divided among those flooded (LH §§53–54).
* Lifting. Gardens above the level of the canal were watered by hand, with a bucket on a counterweighted pole, which is why orchards needed more labour by area than fields.

In the simulation a canal's capacity falls each year by a set fraction unless the labour owed to it is supplied, and recovers as it is dug out. A new canal is a public work with a cost in man-days by its length and section, and it makes arable of the land along it.

### Drinking water and waste

* Households drew water from the canal or the river, carried in jars by their own members or by donkey. The groundwater of the lower plain is brackish, and the sketch gives wells little part (estimate from modern conditions; the excavated houses of Ur had none recorded).
* The better houses of Ur had drains of baked brick under the courtyard and the lavatory, leading to a soakaway of pottery rings stacked in a shaft several metres deep (Woolley and Mallowan 1976).
* Rubbish and waste water went into the street and the canal. No public cleaning is attested.
* The canal through a town was thus its water supply, its road and its sewer. The contamination parameters start at those of the High Medieval France sketch for a river, raised for a canal with a slow current (estimate).

### Walls, quays and temples

* A town wall was a rampart of mud brick, many metres thick at the base, sometimes faced with baked brick. Mud brick weathers in rain and flood, and the sketch starts its upkeep at 1% of its volume a year in bricks and labour (estimate).
* Quays and harbour basins were lined with baked brick set in bitumen.
* Temples and their towers were the king's works, built by gangs on rations with bricks by the hundred thousand. They are public works paid for in barley and labour, with no contractor.

### Decay, collapse and fire

* A mud-brick house needs its roof plastered with fresh mud every year and the foot of its walls kept from damp and salt, and house rental contracts of the following century make the tenant do both (see House rents). A house left unrepaired for a few winters becomes a ruin, and deeds distinguish a built house from a ruined or empty plot.
* The hazard the laws address is collapse. A builder whose house falls and kills the owner is put to death, and he rebuilds at his own cost what falls (LH §§229–233).
* Fire is a small risk. Walls of earth do not burn, and a roof of palm beams, reed mats and mud burns poorly. The fire-risk parameters start far below those of the other sketches.
* Flood is the risk in their place: a breach on a river branch could stand water against the foot of a town's walls and houses.

### Public health

No measure of public health is attested in the south. From Mari the king writes that a woman of the palace is sick with a catching illness, and orders that no one drink from her cup, sit on her seat or lie on her bed; other letters report towns struck by an epidemic and the movement of people between stricken and healthy districts stopped (Sasson 2015). The ruleset can express both as the quarantine of the Late Medieval England sketch, on the scale of a household and a district.

## Demography and health

Nothing of the period measures births, deaths or numbers. There are no census returns, no epitaphs with ages and no tax lists of persons. All figures here are estimates, and most are borrowed.

* Mortality. The sketch takes the model life table the Imperial Rome sketch uses, with a life expectancy at birth of 20 to 30 years, about 30% of infants dying in their first year and half of those born dead before the age of ten. The many infants buried in jars under the floors of the houses of Ur are consistent with it and do not measure it.
* Fertility. A total fertility of 5 to 6 children for a woman who lives to the end of her childbearing years, the rate that keeps such a population level.
* Marriage. Borrowed from later Babylonia (see Households).
* Season. Deaths probably peaked in late summer and autumn, with fevers and diseases of the gut, as in the other hot countries for which there is evidence. The sketch starts with the Imperial Rome sketch's multipliers.
* Disease. Malaria on the edges of the marshes and wherever water stood; dysentery from canal water; and probably schistosomiasis, a parasite of people who stand in irrigation water, whose eggs have been found in a grave more than six thousand years old in Syria (Anastasiou et al. 2014). Epidemics appear in the Mari letters as "the hand of the god" and in the laws as a cause of loss among flocks (LH §266).
* Towns. Towns of ten or twenty thousand were probably less deadly than Rome or Paris. The sketch starts the urban premium at 0 to 10% (estimate).
* Famine reached households as debt and flight before it reached them as death (see Dearth).
* Migration. People moved into towns from villages and from the herding tribes of the steppe, who settled or served as soldiers. They moved out as fugitives from debt and service. Kings moved whole communities. At the end of the period the people of the southern towns left for the north within a few years.
* Rural density. A bur of irrigated land, half of it fallow, to a household of five is about 77 people to the square kilometre of arable, and more where there were orchards (derived from the starting values).

For calibration, the ruleset should hold a rural population level over decades while its canals are kept, and lose it within a few years when they are not.

## Numbers for plausibility and generation

These are the figures a generator and a plausibility check need. Ur's two excavated quarters supply the houses, and almost everything about the city as a whole is an estimate.

### The city

* Extent. Ur's walled mound is about 60 ha (see Region and scales). The sacred precinct, with the stepped tower, the temples, the stores and the house of the high priestess, fills its north-west part, and two harbour basins lie inside the wall, on the north and the west, joined to the river and a canal (Woolley and Mallowan 1976, at second hand for the plan).
* Canals inside the walls. Maškan-šapir, 72 ha within its wall, was crossed by canals that divided it into four or five quarters, with harbours inside the wall, a separate religious quarter and an administrative one, and the debris of potters, smiths and stoneworkers spread among the houses and not gathered in a craftsmen's district (Stone and Zimansky 2004, at second hand). The sketch takes that as the pattern for a large town: water through the middle, quarters between the channels, and trades mixed with dwellings.
* The excavated quarters. Woolley dug 68 houses of the period at Ur (Otto and Einwag 2024). Most lie in two areas: one south-east of the precinct, of more than fifty buildings on about 0.8 ha, with its streets, lanes and wayside chapels (figures at second hand), and one beside the precinct's south-west wall, where families of the temple's staff lived. A third quarter, known from recent excavation and magnetic survey, lay near the south wall, about 250 m from the first: large houses along a wide street, on ground opened for building about 1860 after a king of Larsa restored the city wall (Otto and Einwag 2024).
* Density. Fifty buildings on 0.8 ha is about 60 to the hectare, lanes included, and at five to eight people a house 300 to 500 people to the hectare of built-up quarter (derived). Across a whole town, with its precinct, harbours, canals and open ground, the figure commonly assumed is 100 to 150 (at second hand). The sketch starts a walled town at 125 people a hectare overall and its residential quarters at 350.
* What a town does not have. No market square, no public oven, no mill, no bath and no fountain. Open ground is at the gates, the quays and the temple's forecourt.

### Houses

* Size. The excavated houses of Ur fall into three groups by ground area, of about 35, 76 and 142 m², with one to fifteen rooms, and the largest in the south-eastern quarter has nineteen or more (Miglus 1999, at second hand). The house of a temple steward in the southern quarter covers 236 m², with 16 rooms and a courtyard (Otto and Einwag 2024). The published plans show each house at one moment, and many are composites of several phases of walling up and knocking through.
* Plan. The larger houses have rooms on all sides of a central courtyard, which gives them light and air, since the outer walls are blank. The door from the street opens into a lobby set so that a passer-by cannot see in. Across the court is a long reception room, and behind it in the best houses a chapel with an altar and the family vault beneath its floor. A kitchen with an oven, a lavatory with a drain, and a stair open off the court. The plan is the excavator's ideal type, and many houses are a part of it: two or three rooms in a row, or a court with rooms on one side (Woolley and Mallowan 1976, at second hand).
* Fabric. Walls of mud brick on footings of baked brick, floors of beaten earth under reed mats, doors of wood or of reed-work, and a flat roof of beams, matting and mud (Otto and Einwag 2024, for the first three).
* Storeys. Whether houses had an upper floor is not settled. Woolley held that most had two storeys; Stone (1981, at second hand) and others reconstruct one, with the stair leading to the roof. The house of 236 m² has a stair with baked-brick lower steps and no ground-floor room in which two adults could sleep, and its excavators reconstruct upper rooms over all but the main room (Otto and Einwag 2024). One rental contract lets an upper room by itself (Farber 2021). The sketch starts the two larger groups with an upper floor over half the ground plan and the smallest with none (estimate).
* Generation. Starting shares of houses by ground area: 40% of about 35 m², 40% of about 75 m², 15% of about 140 m² and 5% of 200 m² and more, with a household in each and a second household in a tenth of the larger ones (estimates). Houses share walls, fill their blocks without yards, and the ones in the middle of a block are reached by dead-end lanes.

### Streets

* Streets are unpaved, bent and narrow, about 2 to 3 m for a through street and 1 to 1.5 m for a lane (estimate from the published plans, not measured for this sketch). They carry people and donkeys, and no wheeled traffic.
* Small chapels stand among the houses at street corners, each a room or two with a court, kept by the neighbourhood (Woolley and Mallowan 1976, at second hand).
* A few rooms open on the street and not into the house behind, which the excavator took for shops and a cookshop; the identifications are his and were not checked for this sketch.
* The streets' names in the literature, such as Old Street and Paternoster Row, are the excavator's.

### Fields and holdings

* Shape. A field is a strip with its short side on the canal. A bur laid out as 20 rods by 90, 120 m by 540 m, is the generator's starting plot (estimate, after the strip fields of the Third Dynasty).
* Villages. A village of 20 to 60 households with a bur each, half of it fallow, works 130 to 390 ha, a strip of land 1 to 1.5 km deep along 1 to 3 km of canal (estimate).
* A holding of one bur worked by its holder. Half a bur sown at 20 gur to the bur gives 10 gur, and 9½ after seed. The household of five needs a little over 6 (see Consumption per head), so 3 gur are left for the plough oxen's share, oil, wool and the bad year. Renger (1987, at second hand) reckoned in the same way that a family of five eating 7.2 gur a year needs 14 iku, three-quarters of a bur.
* The same holding let for a third. The tenant keeps 6⅔ gur and has about 6 after seed, which is the household's need with nothing over. A tenant on a bur borrows in any year below the average.
* A farmer of palace land at a quota of 10 gur to the bur sown keeps 9 gur from each bur sown after seed at the starting yield, and nothing at half that yield. He needs to sow about three-quarters of a bur to feed a household, and his arrears begin in the first poor year.
* The debt check. A household that borrows a gur of barley each spring and repays 1⅓ at the threshing floor loses a twentieth of its crop to interest. One that cannot repay owes 1⅓ gur, then borrows again, and after three short years owes more than half a year's food. That is the point at which the starting rules have it pledge a field or a child, and it is reached within the interval between two edicts.
* The yield decides all of these. At the 54 gur to the bur implied by the northern leases, a bur feeds three households and none of them borrows.

### Occupations

No source counts the trades of a town. The starting numbers for each thousand townspeople of Ur, about 200 households, follow from the shares under Classes and are estimates throughout.

- 50 to 60 households living by hire or on rations, 30 to 50 of their people on the temple's rations, and 6 to 10 destitute households;
- 40 to 50 households of cultivators: 25 to 35 of tenants, farmers and gardeners, and 10 to 15 of fishermen and fowlers;
- 10 to 20 households holding service land;
- 40 to 50 households of craftsmen and small traders: 5 to 10 of weavers and fullers; 3 to 5 each of potters, carpenters, reed-workers and builders; 2 to 4 of smiths; 2 to 3 of leatherworkers; 4 to 8 alewives, one to every 25 to 50 households; and 5 to 10 boatmen with a boat;
- 20 to 25 households of notables: 10 to 15 living on shares of temple offices, 5 to 8 of merchants, and 3 to 5 of scribes, judges and overseers;
- 2 to 4 households of the great;
- 50 to 100 slaves, counted in the households that own them.

## What the mechanisms must express

These are the candidate mechanisms the sketch implies. The first list takes the mechanisms of the other three sketches, by the numbers the High Medieval France and Late Medieval England sketches give them and the names the Imperial Rome sketch gives its own, and says what this ruleset adds to each or that it does not use it. The second list is what none of the three has. Each has a judgement of whether it looks general or specific. They are input to deriving the mechanism set, not decisions.

Shared with the other sketches:

1. Calendar (1). The period's calendar cannot be had by an offset from the modern one. It needs months that follow the moon, a thirteenth month added by rule, feasts on days of the lunar month, and no week. Terms fall at harvests, not on dates. General in form; the first lunisolar calendar among the sketches.
2. Money of account (3). Units of talent, mina, shekel and grain. The money is a weight of a good the ruleset also tracks, and enters only through the outside world, which the design's single outside account already provides for.
3. Share of harvest in kind (4). The tenant's third or half, the gardener's two-thirds, the palace's share. The same mechanism, used for rent more than for a levy.
4. Fixed due on a parcel (5). The fixed rent of a lease and the quota on palace land, in barley and not in money. See 35.
5. Labour levy (8), and Rome's labour obligation. The basket. Adds a base, the land a facility serves, and commutation by substitute as well as by payment.
6. Status of person with incidents (9), with Rome's status transition and trade in persons. Three standings that set a scale of fines and fees and little else; slaves bought and sold, with a warranty; manumission paired with a duty to support the former owner, as Rome's is with days of work. Adds a status with a term, entered by default on a debt. See 37.
7. Apportioned lump-sum levy (10). The levy of animals on a community. Thinly attested.
8. Per-load toll (11) and customs duty (32). A toll taken as a share of a cargo in kind, and a tithe paid to a temple on the same base.
9. Farm of a revenue (13), and Rome's concession. See 39, which is the same idea applied to production and sale.
10. Lease and share tenancy (16), and Rome's rural letting. Adds a lease to plant, which ends with the tenant owning half the land, and a lease to reclaim, with easy terms at the start.
11. Market regulation (17). A ruler's list of equivalences and hires, used as the default terms of contracts and the rate for paying one good in place of another; and a retailer, the alewife, who must accept the staple in payment. The wage ceiling of the England sketch (36) is the same list seen as a maximum; here it is a norm.
12. Dearth response (18). None of the price measures. Remission of debts takes their place. See 38.
13. Alms (19). Loans from a temple on easy terms, and ransom of captives in the order family, temple, palace.
14. Institutional household (20). Adds supply by ration, in three goods on two periods, by sex, age and rank, as the normal wage of whole classes, where Rome has it for farm slaves; an institution whose intake is shared out to holders of its offices; and a household of captives kept to work.
15. Military levy (23), and Rome's recruitment. The general call-up, with a census. The standing force is raised by tenure. See 40.
16. Compulsory purchase (24). In the form the England sketch notes for the salt monopoly, with the actor selling: a body of merchants must take the palace's goods at its price.
17. Requisition (25). Boats, donkeys and their crews.
18. Common right (26). Grazing of fallow and stubble, with a date after which fields are closed.
19. Social class (27). Adds lending as a rung of the ladder of wants, and a class defined by a tenure for service.
20. Foundation (29). By a king only: a fort laid out at once, or a canal dug and its land allotted to servicemen. The founder gains soldiers and grain, not rents from burgesses.
21. Grant of standing (30). The standings are things a king builds or endows, a wall, offerings, a quay, and they are lost by destruction or neglect, not sold or revoked by charter.
22. Change of plot (31), and Rome's plot change. Adds the division of one building among heirs into separately owned parts, down to single rooms, and rebuilding on the ruin at a higher level.
23. Public stockholding (33). Granaries exist to pay rations, not to steady a price.
24. Endowed trust (34). Regular offerings that a king sets up for a temple.
25. Bequest rule (35). Equal division among sons with an extra share for the eldest as a parameter; the things divided include parts of a house and shares of an office.
26. Land use of a rural unit (38). The share fallow each year is the choice that matters, through its effect on salt. See 33.
27. Sale on credit (40). Beer against the harvest; the palace's goods against silver in a year.
28. Epidemic and quarantine (42). Borrowed evidence only.
29. Water network (Rome). The same structure put to another use. See 32.
30. Census (Rome). For the levy and for allotting land.
31. Works contract (Rome). Not used: the king's works are done by labour owed and gangs on rations.

Mechanisms of the other sketches that this ruleset does not need: fast days (2), a charge on a change of holder (6), the monopoly facility (7), the sales tax (12), the craft guild (14), the rente (15), the carriage monopoly (21), the jurisdictional patchwork (22), the itinerant household (28), putting out (37), labour withheld (39), the retaining fee (41), and Rome's entitlement, orders, elections, obligatory spending by officers and private benefaction.

Not in the other sketches:

32. Irrigation network. A canal is a facility with a capacity that varies by season. It delivers water to rural units and fields in order from its head, their yield depends on what they receive, and it can be cut at its head. It loses capacity each year unless labour is supplied, by those it serves. A new canal makes arable. Parameters: capacity by month, order of service, water needed by crop, yearly loss, labour to restore it, who owes the labour. It is Rome's water network with fields as the users, a seasonal shortage and upkeep in labour. General for any irrigated country.
33. Soil salinity. A quantity held for each unit of land that rises with each irrigated crop, falls with fallow and flooding, lowers yield, and bars some crops before others. Parameters: rise, recovery, effect on each crop. Specific so far; it is what makes the fallow share a decision with consequences years later.
34. Flood with liability. A hazard that strikes land near harvest, with a duty of upkeep on each holder along a bank and damages owed by the one whose neglect let it through, to the point of his sale. Parameters: frequency, season, land at risk, upkeep, damages. General in form as a hazard for which a household is liable; the other sketches' fire has no liable party.
35. Obligations in kind at an official equivalence. A wage, rent, loan, levy or price may be stated in a good, stays in that good until paid, and may be paid in another at the ruler's rate, while the market price moves apart from that rate. Parameters: the goods that serve as standards, the official rates, which obligations may be paid in which goods. The design holds money as one integer account and goods as stocks, and this ruleset needs debts in goods beside debts in money. Probably general: rents in grain appear in the medieval sketches as a detail and here are the rule.
36. Loan at interest. A household or actor lends silver or a good to another for a term at a rate that depends on what is lent, charged on the loan and not by the year, against a named security, with relief if the harvest fails. Parameters: who lends, rates by good, term, security, relief. The other sketches have arrears, rentes and sales on credit, and none has a loan between households that bears interest. General.
37. Pledge and debt service. On default a creditor takes the security: a crop, a property, or the labour of a member of the debtor's household for a term fixed by law, after which the person is free. Parameters: the order of securities, what may not be pledged, the term, what the creditor may do with a pledged person. It extends the design's rule for a household's deficit and Rome's status transition. General where there is debt bondage.
38. Remission edict. The ruler voids stated classes of debt at accession and at intervals or thresholds: loans at interest for subsistence, arrears owed to the Crown, and service for debt, with trade loans exempt, and in some cases sales made in distress reversed. Parameters: trigger, classes of debt, whether sales are reversed, exemptions, penalty on creditors. Rome's vacant property decree and the England sketch's remission of a tax to decayed towns are acts of the same kind on a smaller scale. Specific so far.
39. Quota contract. An actor hands a household its capital, a flock, a plough team and land, a fishery, or a stock of goods to sell, for a fixed yearly return in kind or silver. The household keeps the excess, owes the shortfall as arrears, and returns the capital in number. Parameters: capital, quota by head or area, allowed losses, term, treatment of arrears. It generalises the farm of a revenue to production and sale, and the stock-and-land lease of the England sketch is its nearest relative. General.
40. Service holding. A parcel, with a dwelling, held from the Crown on condition of personal service, military or other. It cannot be sold or pledged, passes to a son who serves, is kept for a captive, is lost by absence, and is reassigned by the Crown's officers. Parameters: service owed, size by rank, rules of succession, forfeiture and reassignment, whether a substitute or a payment is allowed. The fief of the medieval sketches is a holding for service, but it is a lord's estate with tenants under it; this is a common soldier's field, and it is his wage. Rome pays its soldiers and gives land at discharge. General in form.
41. Office share. A right to a part of an institution's outgoings, measured in days of the year, with a duty of service, that is owned, divided at death, sold, exchanged and pledged. Parameters: the institution, the office, the portion for a day, the duty, whether a substitute may serve. It is close to the rente and the corrody in being an income that is property, and to Rome's saleable place on the dole list. Probably general as a transferable income right.
42. Provisioning outside the market. A class has a share of its staples that it gets from its own land, a ration or a share, and processes at home at a cost in hours: grinding, baking, brewing, spinning and weaving. Parameters: the shares by class, the hours for each task. Rome's share of households that buy bread is a first step towards it. General.
43. Waterways in the settlement. Canals inside the city plane that carry boats, with quays that are gateways within the walls, so that carriage by water reaches into the town and most rural units are reached by water alone. Parameters: which segments are water, the rates by direction. Probably a parameter of the street graph and of carriage.
44. Upkeep and decay of buildings. A building needs labour each year or becomes a ruin within a few, and a ruin is a kind of plot that can be sold and rebuilt. Parameters: upkeep by material, years to ruin. The England sketch has decay as a choice in a shrinking town; here it is the nature of the material. Probably a parameter of building types.
45. Abandonment. A settlement whose water fails loses its harvest, its people and its standings within a few years, and its households move to other settlements with what they can carry. The other sketches have decline by degrees. It may need no mechanism beyond 32 and migration, and should be tested as an experiment: cut a canal at its head.

## Sources

The law collections are cited by the paragraph numbers of Roth 1997, and the figures from the Laws of Hammurabi were checked against L. W. King's translation, published online by the Avalon Project of Yale Law School. Letters are cited from Altbabylonische Briefe (AbB), of which volume 2 is Frankena 1966 and volume 4 Kraus 1968; texts from Ur from Ur Excavations Texts (UET), of which volume 5 is the letters and documents of the period; and royal inscriptions from Frayne 1990.

Two works were read for the figures taken from them: Farber 2021, for prices, wages, sales, rents and the dates of the edicts, and Otto and Einwag 2024, for the houses of Ur. The rest are listed so that what is attributed to them can be traced. Where the text takes a specific figure from one of them it marks the figure as at second hand or not checked; where it cites one for a general finding, the finding is as the literature reports it.

- Adams, R. McC. 1981. Heartland of Cities: Surveys of Ancient Settlement and Land Use on the Central Floodplain of the Euphrates. Chicago: University of Chicago Press.
- Anastasiou, E., K. O. Lorentz, G. J. Stein and P. D. Mitchell. 2014. "Prehistoric schistosomiasis parasite found in the Middle East." The Lancet Infectious Diseases 14: 553–554.
- Charpin, D. 1980. Archives familiales et propriété privée en Babylonie ancienne: étude des documents de «Tell Sifr». Geneva: Droz.
- Charpin, D. 1986. Le clergé d'Ur au siècle d'Hammurabi (XIXe–XVIIIe siècles av. J.-C.). Geneva: Droz.
- Charpin, D. 2000. "Les prêteurs et le palais: les édits de mîšarum des rois de Babylone et leurs traces dans les archives privées." In Interdependency of Institutions and Private Entrepreneurs, edited by A. C. V. M. Bongenaar, 185–211. Leiden: Nederlands Historisch-Archaeologisch Instituut te Istanbul.
- Charpin, D. 2004. "Histoire politique du Proche-Orient amorrite (2002–1595)." In D. Charpin, D. O. Edzard and M. Stol, Mesopotamien: Die altbabylonische Zeit, 25–480. Orbis Biblicus et Orientalis 160/4. Fribourg: Academic Press.
- Civil, M. 1994. The Farmer's Instructions: A Sumerian Agricultural Manual. Aula Orientalis Supplementa 5. Sabadell: AUSA.
- Cohen, M. E. 1993. The Cultic Calendars of the Ancient Near East. Bethesda: CDL Press.
- Damerow, P. 2012. "Sumerian beer: the origins of brewing technology in ancient Mesopotamia." Cuneiform Digital Library Journal 2012:2.
- Diakonoff, I. M. 1985. "Extended families in Old Babylonian Ur." Zeitschrift für Assyriologie 75: 47–65.
- Ellis, M. deJ. 1976. Agriculture and the State in Ancient Mesopotamia: An Introduction to Problems of Land Tenure. Philadelphia: University Museum.
- Ellison, R. 1981. "Diet in Mesopotamia: the evidence of the barley ration texts (c. 3000–1400 B.C.)." Iraq 43: 35–45.
- Englund, R. K. 1991. "Hard work—where will it get you? Labor management in Ur III Mesopotamia." Journal of Near Eastern Studies 50: 255–280.
- Englund, R. K. 2011. Note 2011:3 in Cuneiform Digital Library Notes, on seed and fodder in the field accounts of the Third Dynasty of Ur.
- Farber, H. M. 2021. An Examination of Prices and Wages in Babylonia, ca. 2000–1600 B.C.E. PhD dissertation, University of Chicago.
- Fiette, B. 2018. Le palais, la terre et les hommes: la gestion du domaine royal de Larsa d'après les archives de Šamaš-hazir. Archibab 3. Paris: SEPOA.
- Frankena, R. 1966. Briefe aus dem British Museum (LIH und CT 2–33). Altbabylonische Briefe 2. Leiden: Brill.
- Frayne, D. R. 1990. Old Babylonian Period (2003–1595 BC). The Royal Inscriptions of Mesopotamia, Early Periods 4. Toronto: University of Toronto Press.
- Gasche, H. 1989. La Babylonie au 17e siècle avant notre ère: approche archéologique, problèmes et perspectives. Mesopotamian History and Environment, Memoirs 1. Ghent: University of Ghent.
- Gelb, I. J. 1965. "The ancient Mesopotamian ration system." Journal of Near Eastern Studies 24: 230–243.
- Gibson, McG. 1974. "Violation of fallow and engineered disaster in Mesopotamian civilization." In Irrigation's Impact on Society, edited by T. E. Downing and McG. Gibson, 7–19. Tucson: University of Arizona Press.
- Hammer, E. 2019. "The city and landscape of Ur: an aerial, satellite, and ground reassessment." Iraq 81: 173–206.
- Harris, R. 1975. Ancient Sippar: A Demographic Study of an Old-Babylonian City (1894–1595 B.C.). Istanbul: Nederlands Historisch-Archaeologisch Instituut.
- Horsnell, M. J. A. 1999. The Year-Names of the First Dynasty of Babylon. 2 vols. Hamilton: McMaster University Press.
- Jacobsen, T., and R. McC. Adams. 1958. "Salt and silt in ancient Mesopotamian agriculture." Science 128: 1251–1258.
- Joannès, F., ed. 2001. Dictionnaire de la civilisation mésopotamienne. Paris: Robert Laffont.
- Kepinski-Lecomte, C. 1992. Haradum I: une ville nouvelle sur le Moyen-Euphrate (XVIIIe–XVIIe siècles av. J.-C.). Paris: Éditions Recherche sur les Civilisations.
- King, L. W. 1898–1900. The Letters and Inscriptions of Hammurabi, King of Babylon. 3 vols. London: Luzac.
- Kraus, F. R. 1968. Briefe aus dem Archive des Šamaš-ḫāzir in Paris und Oxford (TCL 7 und OECT 3). Altbabylonische Briefe 4. Leiden: Brill.
- Kraus, F. R. 1973. Vom mesopotamischen Menschen der altbabylonischen Zeit und seiner Welt. Amsterdam: North-Holland.
- Kraus, F. R. 1984. Königliche Verfügungen in altbabylonischer Zeit. Studia et Documenta ad Iura Orientis Antiqui Pertinentia 11. Leiden: Brill.
- Leemans, W. F. 1960. Foreign Trade in the Old Babylonian Period as Revealed by Texts from Southern Mesopotamia. Leiden: Brill.
- Liverani, M. 1990. "The shape of Neo-Sumerian fields." Bulletin on Sumerian Agriculture 5: 147–186.
- Maekawa, K. 1984. "Cereal cultivation in the Ur III period." Bulletin on Sumerian Agriculture 1: 73–96.
- Manning, S. W., et al. 2016. "Integrated tree-ring-radiocarbon high-resolution timeframe to resolve earlier second millennium BCE Mesopotamian chronology." PLOS ONE 11 (7): e0157144.
- Miglus, P. A. 1999. Städtische Wohnarchitektur in Babylonien und Assyrien. Baghdader Forschungen 22. Mainz: von Zabern.
- Oppenheim, A. L. 1954. "The seafaring merchants of Ur." Journal of the American Oriental Society 74: 6–17.
- Otto, A., and B. Einwag. 2024. "Context matters: reflections on the added value of new excavations for the knowledge of early Old Babylonian Ur, 100 years after Woolley." In Ur 1922–2022: Papers Marking the Centenary of Sir Leonard Woolley's First Season of Excavations at Ur, edited by J. N. Postgate and D. C. Thomas, 205–220. London: British Institute for the Study of Iraq.
- Paulette, T. 2012. "Domination and resilience in Bronze Age Mesopotamia." In Surviving Sudden Environmental Change: Answers from Archaeology, edited by J. Cooper and P. Sheets, 167–195. Boulder: University Press of Colorado.
- Postgate, J. N. 1975. "Some Old Babylonian shepherds and their flocks." Journal of Semitic Studies 20: 1–21.
- Postgate, J. N. 1992. Early Mesopotamia: Society and Economy at the Dawn of History. London: Routledge.
- Potts, D. T. 1990. The Arabian Gulf in Antiquity. 2 vols. Oxford: Clarendon Press.
- Potts, D. T. 1997. Mesopotamian Civilization: The Material Foundations. London: Athlone.
- Powell, M. A. 1985. "Salt, seed, and yields in Sumerian agriculture: a critique of the theory of progressive salinization." Zeitschrift für Assyriologie 75: 7–38.
- Powell, M. A. 1987–90. "Masse und Gewichte." Reallexikon der Assyriologie 7: 457–517.
- Pruessner, A. H. 1920. "Date culture in ancient Babylonia." American Journal of Semitic Languages and Literatures 36: 213–232.
- Renger, J. 1987. "Das Privateigentum an der Feldflur in der altbabylonischen Zeit." In Das Grundeigentum in Mesopotamien, edited by B. Brentjes, 49–67. Berlin: Akademie-Verlag.
- Renger, J. 2000. "Das Palastgeschäft in der altbabylonischen Zeit." In Interdependency of Institutions and Private Entrepreneurs, edited by A. C. V. M. Bongenaar, 153–183. Leiden: Nederlands Historisch-Archaeologisch Instituut te Istanbul.
- Robson, E. 1999. Mesopotamian Mathematics, 2100–1600 BC: Technical Constants in Bureaucracy and Education. Oxford: Clarendon Press.
- Roth, M. T. 1987. "Age at marriage and the household: a study of Neo-Babylonian and Neo-Assyrian forms." Comparative Studies in Society and History 29: 715–747.
- Roth, M. T. 1997. Law Collections from Mesopotamia and Asia Minor. 2nd ed. Atlanta: Scholars Press.
- Sallaberger, W. 2014. "The value of wool in Early Bronze Age Mesopotamia: on the control of sheep and the handling of wool in the Presargonic to the Ur III periods (c. 2400–2000 BC)." In Wool Economy in the Ancient Near East and the Aegean, edited by C. Breniquet and C. Michel, 94–114. Oxford: Oxbow Books.
- Sasson, J. M. 2015. From the Mari Archives: An Anthology of Old Babylonian Letters. Winona Lake: Eisenbrauns.
- Seri, A. 2013. The House of Prisoners: Slavery and State in Uruk during the Revolt against Samsu-iluna. Boston: De Gruyter.
- Skaist, A. 1994. The Old Babylonian Loan Contract: Its History and Geography. Ramat Gan: Bar-Ilan University Press.
- Stol, M. 1982. "State and private business in the land of Larsa." Journal of Cuneiform Studies 34: 127–230.
- Stol, M. 1995. "Old Babylonian corvée (tupšikkum)." In Studio Historiae Ardens: Ancient Near Eastern Studies Presented to Philo H. J. Houwink ten Cate, edited by T. P. J. van den Hout and J. de Roos, 293–309. Istanbul: Nederlands Historisch-Archaeologisch Instituut.
- Stol, M. 1997. "Muškēnu." Reallexikon der Assyriologie 8: 492–493.
- Stol, M. 2004. "Wirtschaft und Gesellschaft in altbabylonischer Zeit." In D. Charpin, D. O. Edzard and M. Stol, Mesopotamien: Die altbabylonische Zeit, 641–975. Orbis Biblicus et Orientalis 160/4. Fribourg: Academic Press.
- Stone, E. C. 1977. "Economic crisis and social upheaval in Old Babylonian Nippur." In Mountains and Lowlands: Essays in the Archaeology of Greater Mesopotamia, edited by L. D. Levine and T. C. Young, 267–289. Malibu: Undena.
- Stone, E. C. 1981. "Texts, architecture and ethnographic analogy: patterns of residence in Old Babylonian Nippur." Iraq 43: 19–33.
- Stone, E. C. 1987. Nippur Neighborhoods. Studies in Ancient Oriental Civilization 44. Chicago: Oriental Institute.
- Stone, E. C., and P. Zimansky. 2004. The Anatomy of a Mesopotamian City: Survey and Soundings at Mashkan-shapir. Winona Lake: Eisenbrauns.
- Van De Mieroop, M. 1992. Society and Enterprise in Old Babylonian Ur. Berliner Beiträge zum Vorderen Orient 12. Berlin: Reimer.
- Van De Mieroop, M. 2002. "A history of Near Eastern debt?" In Debt and Economic Renewal in the Ancient Near East, edited by M. Hudson and M. Van De Mieroop, 59–94. Bethesda: CDL Press.
- Verhoeven, K. 1998. "Geomorphological research in the Mesopotamian flood plain." In Changing Watercourses in Babylonia, edited by H. Gasche and M. Tanret, 159–245. Ghent: University of Ghent.
- Walters, S. D. 1970. Water for Larsa: An Old Babylonian Archive Dealing with Irrigation. Yale Near Eastern Researches 4. New Haven: Yale University Press.
- Westbrook, R. 2003. "Old Babylonian period." In A History of Ancient Near Eastern Law, edited by R. Westbrook, vol. 1, 361–430. Leiden: Brill.
- Woolley, L., and M. Mallowan. 1976. Ur Excavations 7: The Old Babylonian Period. London: British Museum Publications.
