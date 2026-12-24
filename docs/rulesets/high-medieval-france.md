# High Medieval France: ruleset sketch

This is the untuned sketch of the High Medieval France ruleset. It states, in the simulation's terms, what the ruleset has to express about food supply, labour, tenure, taxation, and how settlements were founded and grew, so that the mechanism set can be derived from it and from the Imperial Rome sketch together. Numbers are starting values with ranges and sources, not calibrated values. Where a figure is an estimate rather than a reported one, the text says so and says how it was made. Where French evidence is missing and English evidence is borrowed, the text says that too.

France is the ruleset the economy experiments run on first (closing a gateway, halving a harvest, withholding wages, fouling a well, removing an input), so its food and trade chain is specified in more detail than the rest.

## Scope

### Period

The ruleset covers c. 1180 to 1314, from the accession of Philip Augustus to the death of Philip IV.

* It begins when the evidence for Paris becomes dense: Philip Augustus paved the main streets, built the halls at Champeaux and the wall, and his reign produced the first surviving royal accounts (Baldwin 1986; Baldwin 2010).
* It contains the two best sources on urban work and wealth: Étienne Boileau's Livre des métiers of c. 1268, which records the statutes of 101 Paris crafts (Lespinasse and Bonnardot 1879; Millett 1915), and the Paris taille rolls of 1292 to 1313 (Géraud 1837; Michaëlsson 1951, 1958, 1962).
* It ends before the Great Famine of 1315 to 1317 and the Black Death of 1348, which changed wages, rents, tenure and mortality enough to need a ruleset of their own.

The period is one of rising population and land hunger, so the ruleset's defaults describe a full countryside: holdings subdivided, wages low, rents high and grain dear relative to labour (Fourquin 1964; Duby 1968).

### Region and scales

The ruleset's scope is Latin Europe in the period, from the Mediterranean to the North Sea and the Baltic. Its goods, economy, tenures, levies and obligations are general systems with parameters, and regional forms are variants of them.

Its calibration region is the Paris basin within about 100 km of Paris, including the Vexin, Valois, Brie, Hurepoix and the northern edge of the Beauce, together with Champagne, the region of the six fairs and a grain and wine country upstream on the Marne and Seine. The starting values come from there, and its institutions are the worked examples.

Whether a town has a charter, a castle, a fair, a hospital, a leper house or a religious house is a fact about that town, set in its scenario, not a default of the ruleset. The ruleset is exercised at two scales.

* The reference town is one worked combination: a market town of 2,000 to 5,000 people with a commune or a lord's charter, a castle or royal prévôté, a parish church or two, a priory or collegiate church, a hospital, a leper house outside the walls, a weekly market with a halle, and one or two annual fairs. Senlis (commune 1173) and Pontoise (commune 1188) are examples of the type, but the reference town is generic and borrows no specific facts from them.
* The large city is Paris, at about 50,000 people around 1200 (Baldwin 2010) and somewhere between 80,000 and 200,000 or more around 1300. Three separate uncertainties make that range. The first is the count itself: the État des paroisses et des feux of 1328 gives Paris 61,098 hearths (Lot 1929), and Dollinger (1956) argued that this figure is wrong and that the city held about 80,000 people. The second is the number of people per hearth, 3.5 to 4.5 if a hearth is a household (see Households). The third is the change between 1300 and 1328, which no count measures. This range is one of the open questions the simulation can help with.

Each section below gives the general form first, with the reference town and Paris as worked examples, and marks what applies only to a large city.

### Calendar

The ruleset's dates are historical dates expressed in the modern (Gregorian) calendar, with the seven-day week, 24 equal hours a day, and the year beginning on 1 January. Simulated years are years of the period. Every feast and term falls where it fell in the period, converted from its Julian date by adding seven days before 1 March 1300 (Julian) and eight days from then on, so St Martin, 11 November in the Julian calendar, falls on 18 November, and on 19 November from 1300. Feasts therefore keep their real place against the seasons, day length and farm work, which follow the sun at the town's latitude.

Easter is computed for each simulated year by the period's own rule, the Julian computus as Latin Christendom used it, and converted to the modern calendar in the same way. Julian Easter falls between 22 March and 25 April, which is 29 March to 2 May in modern dates before 1300 and 30 March to 3 May from then on. Lent, Ascension, Pentecost and the Ember days are counted from it.

The liturgical year sets the holy days, the fast days and the payment terms across Latin Europe. Each feast below has its Julian date and its modern date before 1300; from 1300 the modern date is one day later.

- Fixed feasts that matter: Christmas (Julian 25 December; 1 January of the next modern year), Epiphany (6 January; 13 January), Candlemas (2 February; 9 February), the Annunciation (25 March; 1 April), St John the Baptist (24 June; 1 July), Sts Peter and Paul (29 June; 6 July), the Assumption (15 August; 22 August), Michaelmas (29 September; 6 October), All Saints (1 November; 8 November), St Martin (11 November; 18 November), and the feast of the town's patron saint, a parameter of the town. In the Paris basin, St Rémi (1 October; 8 October) and St Denis (9 October; 16 October, patron of the kingdom) are also terms and holidays.
- Movable feasts and seasons: Lent, from Ash Wednesday, 46 days before Easter; Easter; Ascension, 39 days after Easter; Pentecost, 49 days after Easter; and the Ember days, the Wednesday, Friday and Saturday after the first Sunday of Lent, after Pentecost, after Holy Cross (14 September; 21 September) and after St Lucy (13 December; 20 December). Weekdays are the same in both calendars, so a day counted from a feast in the Julian calendar keeps its weekday when converted.
- Payment terms: rents and dues fell due on two or four feast days a year, which the ruleset gives as a parameter of each levy. In Paris, rents were commonly paid at Christmas, Easter, St John and St Rémi, and the cens at St Rémi or St Denis. The English quarter days were the Annunciation, St John, Michaelmas and Christmas. St Martin was a common term for leases and for hiring in France and England.
- Days on which work is forbidden: Sundays and roughly 30 to 40 feasts kept as holidays. That leaves 273 to 283 days a year on which work is allowed, a few more where a feast falls on a Sunday. This is the calendar's rule; how many of those days anyone works is a result of the simulation, not a parameter (see Working hours). Work also stopped early on the eves of Sundays and feasts. The ruleset expresses this as a number of hours before sunset; Paris statutes stopped work at Nones or Compline, and after Vespers on Saturdays in charnage, the part of the year when meat could be eaten (Millett 1915), which the ruleset starts at three hours before sunset (estimate).
- Fast and abstinence days: Fridays, Lent, Advent for the devout, Ember days and vigils. Roughly 100 to 150 days a year without meat (estimate). On these days demand moves from meat to fish, eggs (except in Lent), cheese (except in Lent), pulses and vegetables.

The agricultural year in the north under the three-field rotation, with dates from the Paris basin:

- Winter corn (wheat, rye, maslin) sown in October and November.
- Spring corn (oats, barley, peas and vetches) sown in March and April.
- Fallow ploughed in June and again before the autumn sowing.
- Hay in June.
- Grain harvest from late July to early September, with threshing through the autumn and winter.
- Vintage in late September and October.
- Pigs slaughtered around St Martin and into December.
- The hunger gap (soudure) from about May until the new harvest, when last year's grain runs low and prices peak.

The Mediterranean variant, under a two-course rotation of grain and fallow: winter corn sown from October to December, the grain harvest in June and early July, the vintage in September, and the olive harvest from November to January. The hunger gap comes earlier, in spring.

Markets and fairs:

- A town may hold one or more weekly market days and annual fairs of a few days each; both are facts of the town, and the reference town has one market day and one or two fairs.
- Large cities had markets every day for perishables. Paris had them at the halles of Champeaux and at the Grève, and the Lendit fair at Saint-Denis in June.
- Some regions had a cycle of fairs that filled the year, at which much long-distance trade was done, such as the fairs of Champagne and of Flanders. The six Champagne fairs were Lagny (January to February), Bar-sur-Aube (Lent), Provins in May, Troyes in July and August (the "hot fair"), Provins in September and October, and Troyes in November and December (the "cold fair"). Each ran for about six weeks (Bautier 1953). In the simulation a fair cycle matters only as a gateway whose capacity and prices change with the season.

Reading sources:

- Sources are dated in the Julian calendar. To convert a Julian date to the modern calendar, add seven days for dates from 1 March 1100 to 28 February 1300, and eight days from 1 March 1300 (Julian). The ruleset converts every date this way, feasts and terms included. Dates of historical events in this sketch, such as the fall of the Grand-Pont, are given as the sources give them, in the Julian calendar.
- French royal documents began the year at Easter, so a date between 1 January and Easter in such a source belongs to the following modern year. Other places began the year at Christmas or on 25 March.
- Sources often date by feast, as in "the Monday after St Martin", which needs the feast's weekday in that year.
- Sources tell time by the canonical hours (Prime, Terce, Sext, Nones, Vespers, Compline), which divided daylight rather than the clock day, so their times moved with the season. Roughly, Prime is sunrise, Sext midday, Nones mid-afternoon, Vespers late afternoon and Compline nightfall.

### Money

Two moneys of account were used in the region, the livre parisis and the livre tournois. Each was a livre of 20 sous, each of 12 deniers, so 240 deniers to the livre, and they stood at a fixed 4 parisis to 5 tournois (1 l.p. = 1.25 l.t.). The crown increasingly accounted in tournois after it acquired Touraine in the early 1200s, but Paris accounts, rents and tailles were generally in parisis (Baldwin 1986; Spufford 1988).

The ruleset has one money of account, the livre parisis, in the sound coinage of the years before Philip IV's debasements began in 1295. Every price, wage, rent and levy in the ruleset is in that money. The simulation holds all money as a whole number of the ruleset's base unit, one hundredth of a denier parisis: a denier is 100 units, a sou 1,200 and a livre 24,000. Figures in tournois from the sources are converted at the fixed rate, so a denier tournois is 80 units. Prices are held finer than the base unit, in fixed point. The simulation does not model coins.

The coins in use, for reading sources, were the denier, the everyday coin; the obole, a half-denier; the gros tournois from 1266, worth 12 deniers tournois, for larger payments; and gold, which was rare in ordinary transactions in this period.

Rates for comparison with English evidence: about 4 livres tournois to the pound sterling before 1295, so an English penny is roughly 4 deniers tournois or 3.2 deniers parisis. Quotations collected by Spufford (1986) put the pound sterling at 75 to 80 sous tournois between 1204 and 1255, and at 65 sous parisis (about 81 sous tournois) at Calais in 1295 to 1297. English sterling was not debased in this period, so English prices and wages from before and around 1300 convert at this rate into the ruleset's money, and every figure in this sketch converted from English evidence uses it.

From 1295 Philip IV debased the coinage to pay for his wars, so that the same livre tournois held less silver and its rate against sterling rose. Spufford (1986) records two quotations of the pound sterling in England in 1299, at 150 and at 220 sous tournois, both marked uncertain, against about 80 before. The crown returned to strong money in 1306 (Strayer 1980). The ruleset does not model the debasements: its money is the pre-1295 coinage throughout. A later ruleset or a scenario could model them as a change in the silver content of the money of account, which would move prices, rents fixed in money, and the value of debts.

### Units of measure

The Paris measures below are the standards fixed in the seventeenth and eighteenth centuries, which is when they were measured against the metre. The thirteenth-century standards are not known to have been the same, and measures differed from town to town even within the Île-de-France. The ruleset stores and states every quantity in SI units, and uses these values to convert figures from sources.

- Grain (dry measure of Paris): 1 muid = 12 setiers; 1 setier = 2 mines = 4 minots = 12 boisseaux; 1 boisseau = 16 litrons. The setier is about 152 to 156 litres; a boisseau about 13 litres. A setier of wheat weighs roughly 115 to 120 kg at 0.75 to 0.78 kg per litre (estimate from modern wheat bulk densities).
- Wine (liquid measure of Paris): 1 muid = 36 setiers = 288 pintes; 1 pinte about 0.93 litres; 1 muid about 268 litres.
- Salt: measured by the minot, which for salt held four boisseaux rather than the three of the grain minot, so about 52 litres under the later Paris standard, and was reckoned at about 100 livres, about 49 kg, of salt. Salt's bulk density is about 0.9 to 1 kg per litre (estimate), which agrees with that weight.
- Weight: 1 livre (poids de marc) = 2 marcs = 16 onces, about 489.5 g.
- Length: 1 toise = 6 pieds; 1 pied du roi = 12 pouces, about 32.48 cm; 1 toise about 1.949 m. The aune of Paris for cloth is about 1.19 m. A lieue is about 4 km but varied.
- Area: 1 arpent de Paris = 100 square perches of 18 pieds, about 34.19 ares (0.342 ha). The larger arpent of the royal forests (22-pied perch) is about 51 ares and should not be used for arable.

The ruleset's units for each good are given in the next section.

## Goods

The simulation tracks a good only if a household, an establishment or a levy treats it differently from the goods around it. The goods serve a town anywhere in Latin Europe in the period, and each is here for the part it plays across that region. Where a good matters only in some regions, its entry says which; a town elsewhere has little or none of it, or imports it through the outside world. Each good has the unit the ruleset stores it in and, where sources measured it differently, the measure to convert from.

Grain and bread:

- wheat (kg; sources measure it by the setier, about 117 kg, and the boisseau, about 9.75 kg), the preferred bread grain wherever the soil allowed;
- rye and maslin, a mixture of wheat and rye sown together, as one good (kg), the bread grain of poorer soils and poorer households, and the grain that carries ergot;
- barley (kg), for brewing in the north, and for bread and pottage on poor soils and in the Mediterranean;
- oats (kg), for horses and for pottage, and a food grain in wet uplands;
- millet (kg), a spring grain eaten as porridge and bread by the poor in the south-west of France and northern Italy;
- wheat flour and rye flour, as two goods (kg), the products of the mill. Rye flour is ground from rye and maslin;
- wheat bread and rye bread, as two goods (kg), the products of the bakery, which households buy at different prices and by preference, and which differ in the risk of ergotism. Towns commonly sold bread in loaves of a fixed price whose weight followed the price of grain, as under the English assize of bread and in Paris, so the ruleset stores bread by weight and lets the loaf be a presentation.

Barley and millet bread are stylised as rye bread, which they resembled in price and in who ate them, and barley, oats and millet eaten as pottage go from grain to household without a mill. Ergot exposure follows the rye flour and rye bread eaten, scaled by the wetness of the latest rye harvest; counting barley and millet bread as rye bread overstates the exposure where they are common.

Other food:

- pulses, peas and beans (kg), the protein of fast days and of the poor;
- garden produce, vegetables and fruit, as one good (kg), grown in gardens in and around every town;
- chestnuts (kg), dried and ground into flour, a staple of uplands where grain grew poorly, such as the Massif Central, the Cévennes, Corsica and the Apennines;
- meat, fresh beef, mutton and pork, as one good (kg), forbidden on fast days;
- salt pork and lard, as one good (kg), from the pigs killed in late autumn, the stored meat and cooking fat of northern households, forbidden on fast days;
- fresh fish (kg), from rivers, ponds and the coast, eaten near where it was caught because it spoils within days;
- preserved fish, salted, dried or smoked (kg), chiefly herring from the North Sea and the Baltic and dried cod, carried far inland in barrels and eaten most in Lent (Dyer 1989);
- cheese (kg), which keeps for months and travels, forbidden in Lent;
- milk, butter and eggs, as one good (kg), which keep only days and are sold near where they are produced, forbidden in Lent;
- olive oil (litre), the cooking fat and lamp oil of the Mediterranean south, and in the north an import for Lent, church lamps and soap;
- nut and seed oils, walnut, linseed, hempseed and rapeseed, as one good (litre), the vegetable fats and lamp oils of the centre and north, where olive oil was dear;
- honey (kg), the common sweetener and the base of mead;
- salt (kg; sources measure it by the salt minot, about 52 litres or 49 kg under the later Paris standard), needed everywhere for preserving meat, fish, butter and cheese, made in coastal salt pans on the Atlantic and the Mediterranean and from inland brine springs, carried far, and a heavily taxed good later, though not under a royal salt tax in this period.

Drink:

- wine (litre; sources measure it by the muid of Paris, about 268 litres, and in long-distance trade by the tun, roughly 900 litres, an estimate), the main drink wherever vines grew, which in this period included the Paris basin, and an export by river and sea to England, Flanders and the rest of the north;
- ale, cervoise (litre), the main drink of the north beyond the vine, in England, the Low Countries and northern Germany, and a minor drink in wine country: in Paris the brewers had their own statute in the Livre des métiers. The brewer malts barley or oats as part of brewing, so malt is not a separate good. Hopped beer, brewed in northern Germany and the Low Countries by the end of the period, counts as ale.

Cider and perry, drunk in parts of Normandy and the Basque coast, are not tracked; a ruleset for those regions would add them.

Fuel and light:

- firewood (kg; sold by the cartload, about 0.5 t, an estimate, since the later corde and voie were defined after this period), the fuel of households almost everywhere;
- charcoal (kg; sold by the sack, about 50 kg, an estimate), for smiths, metal-workers and the smelting of iron, and lighter to carry than wood;
- peat (kg), the household fuel of Holland and Flanders, where wood was scarce, and of parts of England;
- sea coal (kg), from a few coalfields, such as those around Liège and Newcastle, carried by water and used by smiths and lime-burners more than by households in this period (Galloway, Keene and Murphy 1996);
- tallow candles (kg), the light of ordinary households;
- wax, beeswax and the candles made from it, as one good (kg), burned in quantity by churches and the rich, and often owed to churches as a due.

Water:

- water (litre). A well, fountain or stretch of river has a capacity, a flow in cubic metres a day. Each day households draw from it, a bucket of about 10 litres at a time, up to that capacity; what they draw is used that day and never held as a stock. Water a water-carrier brings from the river is counted once, when it reaches the household. A cistern, which castles and some houses in the dry south had, is the one store of water: a stock in litres with a capacity, filled by rain or by carriage.

Building materials:

- building stone (m³; Paris sources measure it by the cubic toise, about 7.4 m³), for churches, walls, bridges and the ground floors of town houses, quarried as near the work as possible, since it is costly to carry except by water;
- lime (kg; sold by the muid, as plaster), burned from limestone or chalk for mortar wherever stone or brick was laid;
- plaster (kg; sold by the muid of plaster, whose volume is uncertain), burned from gypsum where it is found, as in the Paris basin, for rendering timber-framed walls and for floors; elsewhere lime and clay take its place;
- timber (m³), oak and other woods for framing, boards, ships and barrels;
- brick (piece; sold by the thousand), the walling material where good stone is scarce, as in Flanders and the Low Countries, the Baltic coast, Lombardy and the country around Toulouse;
- roof tiles and slates, as one good (piece; sold by the thousand), the roofing of towns that wanted to be safe from fire, with slate where it is quarried, as in Anjou, Brittany and the Ardennes;
- thatch and straw, as one good (kg; sold by the botte, about 5 kg, an estimate), the roofing of the country and of poor quarters, and bedding for people and animals;
- sand (kg; sold by the cartload), for mortar;
- lead (kg), for the roofs of churches and castles, gutters, water pipes and the cames of windows, mined in a few districts and carried far;
- glass (kg), window glass and vessels, made in glasshouses in the forests and bought mainly by churches and the rich.

Cloth and clothing:

- wool (kg), shorn from sheep everywhere, and in the cloth towns of Flanders, Artois and Brabant imported from England for the best cloth (Munro 2003);
- yarn (kg), woollen yarn, spun mostly by women at home in town and country and often put out to them by drapers;
- unfinished cloth (m²), woven but not yet fulled, dyed or finished, which passes between weavers, fullers, dyers and finishers, who were separate trades in the cloth towns (Munro 2003);
- coarse woollen cloth (m²; sold by the aune, about 1.19 m in Paris, in widths that varied), the everyday cloth made from local wool in most towns, sold undyed or dyed with woad;
- fine woollen cloth (m², as coarse woollen cloth), the dyed cloth of Flanders, Artois, Brabant and northern France and, by the end of the period, of Italy, which takes more labour, dyestuffs and alum and was the chief manufactured export of northern Europe (Munro 2003);
- dyestuffs, woad for blue, madder for red, weld for yellow and kermes for the costliest reds, as one good (kg); woad was grown in Picardy and Thuringia, madder in Flanders and Zeeland, and kermes gathered around the Mediterranean (Munro 2003);
- alum (kg), the mordant that fixes dyes in cloth, imported from Asia Minor by Genoese merchants (Munro 2003);
- flax and hemp, as one good (kg), the fibres of linen, canvas and rope, grown widely as a field and garden crop;
- linen cloth (m², as woollen cloth), for shirts, sheets and sails; the linen-weaver's recipe includes spinning, so linen yarn is not a separate good;
- cotton (kg), raw cotton imported from the Levant and southern Italy, regional to northern Italy, where it was spun for fustian (Mazzaoui 1981);
- fustian (m², as woollen cloth), a cheap cloth of linen warp and cotton weft, made in the towns of Lombardy from the twelfth century and exported widely (Mazzaoui 1981); it is an ordinary cloth that households buy as they would coarse woollen or linen cloth;
- furs (pelt), from rabbit and lamb for most households to squirrel and ermine for the rich, the common lining of winter garments in the north; the costliest came from the Baltic and Russia;
- clothing (piece), garments made by tailors from cloth and furs, which households buy new or second-hand and wear out;
- shoes (pair), which wear out much faster than clothing, so every household buys them often and shoemakers are among the commonest crafts of any town. In Paris they were the largest craft in the 1292 roll (Géraud 1837, as tabulated in Gies and Gies 1969).

Animal products:

- hides and leather, as two goods (hide), from the butcher to the tanner and on to the shoemaker, saddler and glover;
- tallow (kg), from butchers to chandlers and soap-makers;
- parchment (skin), needed wherever there is administration, a church or a school, for charters, accounts, court rolls and books. Paper, made in Spain and Italy and coming into use in the south by the end of the period, is not tracked separately;
- soap (kg), soft soap from tallow or oil and wood ash in the north and hard soap from olive oil in the Mediterranean, used by fullers as well as households.

Metals:

- iron ore (kg), dug in mining districts, such as the Pyrenees, the Dauphiné, Normandy and Styria, and smelted near the forests that supply the charcoal;
- iron (kg), bar iron and steel, the smith's material;
- tools and ironware (kg), ploughshares, sickles, scythes, knives, pots, horseshoes and locks, which households, farms and crafts buy and wear out;
- nails (kg; sold by the thousand), used in quantity in timber building, roofing and shipbuilding;
- copper and tin, with their alloys brass, bronze and pewter, as one good (kg), for pots, bells and tableware;
- arms and armour (kg), bought by garrisons, lords, and burgesses who owe service in a town's militia.

Wares and vessels:

- pottery (kg), cooking pots, jugs and storage jars, made in every region and bought by every household;
- barrels (piece, of a standard size the ruleset sets), the containers in which wine, ale, preserved fish, salt and many dry goods travelled, made by coopers wherever these were shipped;
- rope (kg), from hemp, for ships, wells, cranes and hauling;
- pitch and tar (kg), boiled from resinous wood where pine forests stand and shipped to ports for caulking ships and proofing rope;
- vessels, boats and ships, held as carrying capacity (tonne of burden, so a 50-tonne boat is 50 units), built in ports and river towns from timber, nails, rope, pitch and linen for sails, and the capital of carriage by river and sea as draught animals are of carriage by land.

Fodder:

- hay (kg; sold by the botte), the fodder that carriage depends on.

Livestock:

- horses and mules, as one good (head), the draught and pack animals of carriage and, in places, of ploughing; mules carried most pack loads in the south and across the Alps and Pyrenees;
- cattle (head), oxen for ploughing and carts, cows for milk and calves, and beef;
- sheep and goats, as one good (head), for wool, milk, meat and manure; goats count mainly in the uplands and the Mediterranean;
- pigs (head), kept in town as well as in the country and fattened in the woods in autumn;
- poultry, hens, capons and geese, as one good (head), kept by most households and commonly owed to lords as dues in kind beside the cens.

Costly goods:

- spices and sugar, pepper, ginger, cinnamon, cloves, saffron and cane sugar, as one good (kg), imported from the East and the Mediterranean by Italian merchants, sold by spicers and apothecaries, and bought by rich households for seasoning, preserves and medicine; a household treats sugar as one more costly spice rather than as a substitute for honey;
- silk (kg), raw silk and silk thread, imported, for the silk crafts of Lucca, Paris and other cities;
- silk cloth (m², as woollen cloth), silks, velvets and cloth of gold, woven in Italy, Byzantium and the Muslim Mediterranean and in some northern cities, and bought by the rich and by churches for vestments and hangings;
- precious metal (kg), silver and gold as bullion, mined in a few districts and otherwise imported, the goldsmith's material; it is a good, not money, since the ruleset holds money in its money of account and does not model coins;
- plate and jewellery (kg of worked silver and gold, with any stones and pearls set in it), made by goldsmiths and held by rich households and churches as a store of value as well as for use, pledged and melted in need;
- books (piece), written and often illuminated on parchment by scribes and illuminators, and bought by churches, religious houses, schools and the university, and rich households.

Precious stones and pearls are not tracked apart from the plate and jewellery they are set in. Other costly goods, such as ivory and incense, are not tracked.

That is 83 goods, inside the design's ceiling of 100.

## Food supply

### Rotation and land

Two rotations divided the region. The three-field rotation, a field in winter corn, a field in spring corn and a field in fallow, rotating each year, spread across the loams of the northern plains in this period. The two-field rotation of half fallow held in the Mediterranean south, where spring corn did poorly in the summer drought, and on poorer and drier soils in the north (Duby 1968). The ruleset gives each rural unit a rotation, two-field or three-field, and the fraction of its arable in each course. In the Paris basin the three-field rotation dominated, and the two-field survived in parts of Champagne (Duby 1968; Fourquin 1964).

### Seed and yields

Seed rates are not well recorded for France in this period. English demesne accounts give wheat sown at about 2 to 4 bushels an acre, about 180 to 360 litres a hectare (Campbell 2000, borrowed from England). Converted, that is about 135 to 275 kg a hectare, or 0.4 to 0.8 setier per arpent. The ruleset should start at 200 kg of wheat a hectare (about 0.6 setier per arpent) and a little more for oats.

Yield ratios (harvest to seed):

* Slicher van Bath's (1963) collection of yield ratios puts most of north-western Europe in this period at 3 to 4.5 to 1 for wheat. English demesnes average about 4 to 1 (Campbell 2000).
* The rich loams of the Paris basin and of Artois did better. The accounts of Thierry d'Hireçon's estates in Artois in the 1320s, discussed by Duby (1968), show wheat yields far above the English average, around 8 to 1 and more in good years. These were exceptionally well-managed estates and are an upper bound, not a typical value.
* The ruleset should start at 4.5 to 1 for wheat and maslin, 3.5 to 1 for oats, with a range of 3 to 7 for wheat.

At 200 kg a hectare and 4.5 to 1, a hectare of wheat yields about 900 kg gross, or 700 kg net of seed. That is about 12 hectolitres a hectare gross, which is inside the range usually given for medieval northern France (estimate derived from the figures above).

### Year-to-year variation

* Harvests vary from year to year by more than they do from place to place. The ruleset should start with a coefficient of variation of 0.2 to 0.25 for the yield ratio, from the long English demesne series (Campbell 2000; Campbell and Ó Gráda 2011, borrowed from England).
* Variation is strongly correlated across the hinterland, because weather is. Start with a correlation of 0.7 between rural units within 50 km, falling to 0.4 at 200 km (estimate; English evidence shows regional harvest failures moving together, but no French correlation series exists for this period).
* Bad years cluster. A first-order autocorrelation of 0.1 to 0.2 in yields is a reasonable starting value (estimate). The famine of 1315 to 1317, just after the period, was three bad harvests in a row, and the ruleset should be able to produce runs of two or three bad years at a rate of perhaps once or twice a century.
* Wine varies more than grain. Start with a coefficient of variation of 0.35 to 0.5 (estimate).

### Storage and loss

* Grain stored on the farm and in granaries lost weight and quality to rats, weevils, damp and mould. The ruleset should start at 5% a year in good granaries and 10 to 15% in poor storage (estimate; English purveyance accounts show grain held for months with recorded losses, Claridge and Langdon 2011, but give no single rate).
* Grain kept better unthreshed in the sheaf than as threshed grain, so rural units should hold their stock as unthreshed grain until they sell it.
* Flour keeps weeks, not months. Bread keeps a few days. The ruleset gives flour a spoilage of 8% a week, so that half a stock is lost in about eight weeks, and bread 20% a day after the second day (estimate). These rates stand for stock that becomes unfit to eat, not for loss of weight.
* Wine of this period did not age well. New wine was drunk within the year, and the price of old wine fell when the new vintage came in. Start with a loss of 10% a year and a price penalty for wine older than a year (estimate).

### Carriage

The best evidence for costs by mode in this period is English. Masschaele (1993, p. 273), from royal purveyance accounts of the decades before 1348, found the cost per ton-mile of carriage by land, river and sea to be roughly 8 to 4 to 1. English road carriage of grain cost about 1 to 1.5 pence sterling per ton-mile around 1300 (Masschaele 1993, borrowed from England). Converted at 3.2 deniers parisis to the penny, 1.016 tonnes to the ton and 1.609 km to the mile, that is about 2 to 3 deniers parisis per tonne-kilometre.

Starting values (estimates from the English figures above and from Langdon 1986 on speeds):

- Two-wheeled cart with one or two horses: 500 to 800 kg; 25 to 35 km a day loaded; about 2.5 deniers parisis per tonne-km, the middle of the range above.
- Ox cart: similar loads; 15 to 20 km a day, since oxen walk at 1.5 to 2 miles an hour (2.4 to 3.2 km/h) against a horse's 3 to 4 (4.8 to 6.4 km/h) (Langdon 1986).
- Pack horse or mule: 100 to 150 kg; 30 to 40 km a day; about 4 deniers parisis per tonne-km, since it carries less for the same driver.
- Porter on foot: 30 to 50 kg; used only inside the town.
- River boat on a navigable river, such as the Seine and its tributaries: 10 to 50 t; downstream 30 to 60 km a day, upstream, hauled by men or horses, 10 to 20 km a day; about 1.25 deniers parisis per tonne-km before tolls, half the cart's cost as in Masschaele's ratio.
- Sea-going ship: 30 to 200 t of burden; 50 to 150 km a day under sail, depending on the wind, with days in port waiting for weather; laid up or sailing at risk in the winter months; a rate of one-eighth of the cart's per tonne-km before port dues and tolls, from Masschaele's ratio; and loading and unloading at each port of a day or more and a charge per tonne (estimates). The rate is set as a ratio of the road rate so that it follows the road rate if that changes.

A cost of 2.5 deniers parisis per tonne-km means that carting 100 kg of wheat 10 km costs 2.5 deniers, 2.5% of its value at about 1 denier parisis a kilogram. At 50 km it is 12.5%. So the cart alone does not explain why a city's grain comes from where it does; tolls, the time a cart and its horses are away, and the capacity of the road do as much. The ruleset should charge both the money cost and the hours, as the design's model of carriage does.

A large city on a navigable river:

* A city that grows large as a seat of government, a church centre or a market, such as a royal capital or a great bishop's seat, outgrows the grain its carts can bring from the countryside around it. If it stands on a navigable river, it draws grain, wine and firewood by water from a basin far wider than its cart hinterland, and the river sets which regions feed it. Paris is the worked example: grain came down the Seine and the Marne from the Brie and Champagne and down the Oise from Picardy and the Vexin, wine came by both rivers, and firewood came by water from upstream, while the Beauce, south-west of Paris and off the rivers, sent grain by road through Étampes (Fourquin 1964). London on the Thames and Cologne on the Rhine are other cases.
* Firewood carried by road was viable only over short distances: up to 18 to 20 km in the early fourteenth century around London (Galloway, Keene and Murphy 1996). A large city's further wood had to come by water.
* Such a city's river merchants often held privileges over its river trade, which raise the cost of river carriage to outsiders. The ruleset expresses these as a corporate actor with a monopoly on a stretch of river, stylised as a fee on river shipments by outsiders, charged as a share of the value of the goods at the city's price on arrival, starting at 5% (estimate). Paris is the worked example: the hanse of the marchands de l'eau, whose charter from Louis VII (1171) confirmed an old right that goods brought by water between the bridge of Mantes and Paris had to be carried by, or in partnership with, a member of the hanse (Picarda 1901). What the partnership divided, and who supplied its capital, is not established here.

### Markets and halles

* A market town has a market place, often with a covered hall (halle), where grain, bread and meat are sold on market day under the regulation of the lord or the town. Selling grain outside the market, or buying before the market opens to resell (forestalling), was forbidden in most town customs. The ruleset expresses this as: grain sold in the town must pass through a market, and households may buy only at their assigned market. The reference town has one market place with a halle.
* A large city has several markets, often specialised by good, and landing places on its river or quay where goods arrive from outside. The simulation's model of one market per catchment, with carriage to each, fits this if each landing place is a gateway and each market a market. Paris is the worked example: the general market at Champeaux, where Philip Augustus built two halls in 1183 (Baldwin 2010); the port and square of the Grève, where grain, wine and wood landed from the river, a gateway; and the meat markets of the Grande Boucherie by the Châtelet and elsewhere.

### Stockholders

* Households hold their own grain where they have it. Rural households hold most of the harvest, unthreshed, and urban households of middling means hold a few hundred kilograms. Poor urban households hold almost none and buy bread or flour weekly.
* Ecclesiastical and seigneurial granaries hold the grain of tithes and champart and the produce of demesnes. These could be large: in the Paris basin the abbeys, chapters and the crown received a substantial share of the region's grain in kind (Fourquin 1964). They released grain to market on their own schedule, and in dearth they were the stock that the city's food supply depended on.
* Merchants, including the bakers themselves, buy from rural units and granaries and hold stock in town. At Paris these were the grain merchants of the Grève and the hanse.
* The stock release rule in the design (release at the rate that makes stock last to the next harvest, faster as the price rises) applies to all of them. The ruleset should let ecclesiastical granaries release more slowly than merchants, holding a reserve of perhaps a quarter of their receipts against dearth (estimate).

### Consumption per head

The ruleset gives consumption by age and sex as fractions of an adult male equivalent.

- Bread grain: 230 to 290 kg of wheat or maslin per adult-male equivalent per year (2 to 2.5 setiers), or roughly 0.65 to 0.8 kg of grain a day (estimate from the calorie needs of manual workers at 2,800 to 3,500 kcal a day with 60 to 75% from grain, a range used for medieval England by Dyer 1989). Averaged over all ages, about 190 to 230 kg per head.
- Wine: 0.5 to 1 litre a day (about a half to one pinte) for an adult man in a town of the wine-drinking regions; less for women and in the countryside, and little where ale is the drink (estimate calibrated on Paris, which was among the largest wine-drinking cities in Europe; there is no thirteenth-century per-head figure).
- Meat: 20 to 40 kg per head per year in a large city such as Paris and less in the reference town and the country (estimate from late-medieval English and French urban figures; Dyer 1989, borrowed from England). Fish replaces it on fast days.
- Firewood: 1 to 2 t per household per year in town for cooking and heating, more in a household with a hearth trade (estimate).
- Salt: about 5 to 8 kg per head per year, including salting meat and fish (estimate).
- Water: 10 to 20 litres per head per day for drinking, cooking and washing, more for crafts such as dyeing, tanning and brewing (estimate).

A household of four or five, about 3.5 adult-male equivalents, needs 805 to 1,015 kg of bread grain a year (7 to 9 setiers). For this check, assume a fully employed labourer who earns 5 deniers parisis a day for 260 days, 1,300 deniers or about 108 sous a year. That is an assumption about one household, not what the simulation pays: the simulation pays for the days a worker is hired.

- Bought as grain at 1 denier parisis a kilogram (10 sous a setier), the household's bread grain costs 805 to 1,015 deniers, 62 to 78% of the wage, before it is milled or baked.
- Bought as bread, it costs more. The miller's toll takes one-sixteenth of the grain, so the grain eaten costs 16/15 of its price; the baker's allowance adds 0.15 denier per kilogram of grain baked; milling to 85% flour by weight and baking at 1.3 kg of bread per kilogram of flour turn the grain into about 890 to 1,120 kg of bread a year (estimates). Bread then costs about 1.23 deniers per kilogram of grain eaten, 990 to 1,245 deniers a year, 76 to 96% of the wage.

Either way, the poorest households cannot absorb a doubling of the grain price without hunger, and a household that buys bread has less margin than one that buys grain or flour and bakes at a banal or hired oven. That is the margin the dearth experiments should probe. The wage and grain price are both starting values. A household with a second earner has more room, and one whose earner is hired on fewer days has less.

Prices: the normal price of wheat in Paris around 1300 is an estimate. English wheat around 1300 sold for about 5 to 7 shillings sterling a quarter (Farmer 1988, borrowed from England); converted at 3.2 deniers parisis to the penny and 0.54 quarter to the setier, that is 8 to 12 sous parisis a setier, or about 0.8 to 1.2 deniers parisis a kilogram. The ruleset should start at 1 denier parisis a kilogram (about 10 sous a setier), with prices in dearth years two to four times that.

### Intervention in dearth

* Princes and towns responded to dearth with regulation more than with stocks. Measures recorded in France, the worked example, include bans on carrying grain out of a district, orders to sell stock held in granaries, price ceilings on bread grain, and rules forbidding forestalling (Fourquin 1964; Baldwin 2010). The ruleset should express these as actions an actor takes when the price crosses a threshold: an export ban (closes outbound carriage from rural units in a jurisdiction), a forced release (raises a stockholder's release rate), and a price ceiling (caps the city price, which rations the market).
* A public granary or grain dole was the exception in this period. In most towns alms took their place: hospitals, religious houses, confraternities and the prince distributed bread, more of it in famine. The ruleset expresses this as a transfer of bread from corporate actors to poor households, each with its own budget, rather than a dole with a list of recipients. Paris is the worked example: it had no public granary or dole, and the Hôtel-Dieu, the religious houses and the confraternities distributed bread, with royal alms in famine (Farmer 2002).
* The bread assize, in which the weight of the fixed-price loaf followed the price of grain, made the baker's margin a regulated quantity. The ruleset should give bakers a fixed allowance per kilogram of grain baked, so that the price of bread follows grain plus that allowance.

## Labour

### Statuses of person

A status is legal standing: the law a person is under, the levies they owe and what they may do. It is separate from class, which is social standing (see Classes). Five statuses matter across Latin Europe, and others in parts of it. Free, unfree and noble are statuses of birth; cleric is entered by ordination; burgess by admission to a town.

* Free. No personal dues. Pays dues only on what he or she holds. May marry, move and bequeath freely.
* Unfree (serf, villein, homme or femme de corps). A hereditary status that binds a person to a lord and carries personal incidents. The general form has a small head-tax, typically a few deniers a year (chevage in France); a fine for, or the lord's consent to, marriage outside the lordship (formariage in France, merchet in England); the lord's claim on a serf's movables, or a share of them, at death if there is no heir living in common with the deceased (mainmorte); the lord's arbitrary taille or tallage; and often heavier labour services and a ban on leaving. Parameters: which incidents apply, their rates, the price of manumission, and whether a year and a day of residence in a chartered town frees a serf, as many town charters provided.

  The share of unfree people varied more than any other parameter of the ruleset, from almost none to a majority of the countryside. Serfdom had largely disappeared in Normandy; English villeinage was widespread and carried heavy labour services; mainmorte persisted in Burgundy, Franche-Comté and Champagne; the remences of Old Catalonia were being tied more closely to the land; and Italian communes freed the serfs of their territories, as Bologna did in 1257. In the Paris basin, many serfs bought their freedom from ecclesiastical lords, collectively by village, in the mid-thirteenth century, often for large sums paid over years (Fourquin 1964), and Louis X's ordinance of 1315 offered manumission to royal serfs. By 1300 serfdom was a minority status around Paris, and the ruleset's defaults follow that. A serf household may buy manumission at a price set by the lord.
* Noble. A free person of a noble family, or one knighted. Holds fiefs and owes their service in war, and claims exemption from the town's taille and from most dues that mark the commons. Nobility passes by birth through the male line; the ruleset lets the prince ennoble a household as a rare event. Parameters: exemptions, the service owed, and whether a noble may trade without losing the status.
* Cleric. Subject to church courts and exempt from most lay taxes, including the town's taille in many towns, which was a constant source of dispute. Students at Paris and Oxford were clerics, and women were excluded from the universities (Green 2000). Canons are clerics, and in the ruleset monks are too. Gratian's Decretum (C. 12 q. 1 c. 7), of about 1140, sets clerics and those vowed to God apart from the laity, the Decretals of Gregory IX (X 5.39.9 and 5.39.24), of 1234, protect monks and lay brothers from violence as they do clerics, and the church courts generally treated monks as clergy. A religious house could still owe tenths to the pope and the king, and dues on its lands. A cleric may not run most crafts.
* Burgess or citizen (bourgeois). A free inhabitant of a chartered town admitted to its privileges, typically after a year and a day of residence and the holding of property or a hearth. Where the town governs itself, burgesses swear its oath, pay its taille and may hold its offices. In Paris, the status mattered for membership of the hanse and for eligibility as échevin.

Slavery, distinct from serfdom, existed in Mediterranean cities. In Genoa in the second half of the thirteenth century, the notarial records show Muslim and eastern slaves serving merchants, craftsmen and wealthy families, many of them sold or sold on soon after they arrived (Balard 1968). The ruleset allows, where a town calls for it, an enslaved person as a resident dependant owned by a household, whose ownership passes by sale or bequest, with no levies or wages of their own. The Paris basin has none, and the reference town has none.

Jews are a further status in much of the region, with their own levies, such as the prince's tallages of Jews, and their own restrictions. They were expelled from England in 1290 and from France in 1306. The 1292 roll lists about 100 Jewish households in Paris. The ruleset includes the status so the mechanism set supports a status with its own levies and its own exclusions from occupations, but the reference town need not have Jewish households.

### Households

* Rural households averaged about 4 to 5 people (Fourquin 1964). Urban households were smaller, about 3.5 to 4.5 people, with more single-person households of widows, servants and journeymen lodging alone (estimate). This is the number of people per hearth used in reading the 1328 hearth count, one of the three uncertainties in the population of Paris (see Region and scales).
* Resident dependants are part of the household: servants (in Paris mostly women, of whom 199 appear as taxpayers in 1292, Géraud 1837), apprentices living in the master's house, and some journeymen. The ruleset should start with 10 to 20% of urban households holding one or more resident servants or apprentices (estimate).

### Occupations

The 1292 roll gives occupations for many Paris taxpayers. The largest, as tabulated by Gies and Gies (1969) from Géraud's edition: shoemakers (366), furriers (214), maidservants (199), tailors (197), barbers (151), jewellers (131), cooks and food-sellers (130), old-clothes dealers (121), pastry-cooks (106), masons (104), carpenters (95), weavers (86), chandlers (71), mercers (70), coopers (70), bakers (62), water-carriers (58). These are taxpayers, not workers, and a taxpayer stood for a household; the roll undercounts the poor, who were below the threshold, and wage-earners in others' households.

The ruleset needs occupations grouped by what the simulation does with them, with the Paris crafts as variants:

- agricultural labour (rural units and fields inside the plane);
- food: baker, miller, butcher, fishmonger, cook, brewer, tavern keeper, wine crier;
- cloth and clothing: weaver, fuller, dyer, draper, tailor, old-clothes dealer;
- leather: tanner, currier, shoemaker, saddler, glover;
- metal: smith, farrier, locksmith, cutler, goldsmith;
- building: mason, carpenter, roofer, plasterer, labourer;
- carriage: carter, boatman, porter, water-carrier;
- trade: mercer, spicer, grain merchant;
- services: barber-surgeon, bath-keeper, physician, scribe, servant;
- clergy and the university;
- officers of corporate actors: sergeants, provosts, receivers, watchmen.

In the reference town, perhaps 30 to 50% of household heads work the fields around it, and the crafts are those of a market town: baker, butcher, smith, carpenter, mason, weaver, shoemaker, tanner, tavern keeper and a few merchants (estimate).

The ruleset says how the heads of a class's households divide among occupations, whether or not they run a workshop. No source counts them all, so the shares are worked out as follows, and are estimates:

* In a large city, artisans and notables are in proportion to the counts of the 1292 roll above, with the jewellers taken as goldsmiths and the cooks and food-sellers as cooks. The counts given are the largest, so each trade without one stands at 29, half the smallest given. The artisans come to 2,411 taxpayers, 638 of them in the 22 trades without a count, and the notables to 346, 145 of them in five such trades. The water-carriers' 58 are set against the number of labourers that the class shares give beside those artisans, which makes about 3%.
* In a market town, artisans are in proportion to workshops. The trades listed for every 1,000 people under Numbers for plausibility and generation come to 17.5 at the middle of their ranges. The other trades with a count in the 1292 roll are set against its shoemakers, and those without one, and the furriers, whose trade was a luxury, are guessed at about a third of a workshop each. That makes about 34 workshops for every 1,000 people.
* The class shares give the same 1,000 people about 78 households of artisans, at 4.5 people to a household. The ruleset assumes that the list counts masters with a workshop, and that the other heads are journeymen, who divide among the trades as the workshops do. So shoemakers are 12% of a market town's artisans, or about 9 heads for every 1,000 people, where the list has 3 to 5. No source supports the assumption.
* In a market town, the low end of the 30 to 50% of heads who work the fields, less the 20% who are peasants, leaves 10% of all heads, or 40% of the labourers, as farm labourers.
* The other labourers' trades, and those of a market town's notables, are guesses. Priests, provosts, receivers and students have no share, since their number follows from parishes, offices and colleges. Nor have servants and farm workers who live with their employer, or those hired only for the harvest or the vintage.

### Working hours

* The working day ran from dawn to dusk, with breaks for meals. Millett (1915), from Boileau, puts the hours worked at about 14 in summer and 8 in winter; at 48.9° N, daylight from sunrise to sunset is about 16 hours at midsummer and 8 at midwinter. The ruleset derives daylight from the date at the town's latitude, and paid hours from daylight less breaks and any early closing (starting at two hours of breaks at midsummer, falling to half an hour at midwinter; estimate).
* Many crafts forbade night work, because work by candlelight was thought poor and because it let a master evade the rules on hours. Among them were goldsmiths, weavers, chest-makers, pewterers and locksmiths. Millers and brewers worked day and night. Work for the king, the queen and the bishop was exempt (Millett 1915).
* Holy days are in the calendar above. Bakers were forbidden to bake on Sundays and on their patron's feast (Millett 1915).

The calendar says only when work is forbidden. The days a person works are a result of the simulation: workers are matched to jobs each week and work the days an establishment hires them, and an establishment that cannot cover its wages sheds labour, so underemployment emerges rather than being set. As a calibration check on that result, a fully employed urban wage-earner worked about 250 to 260 days a year (estimate from the list of feasts and from Geremek 1968 on Paris wage-earners); a calibrated city should produce something near that for labourers who find steady work, and fewer for the rest.

Peasant labour is not measured in days a year. It is seasonal and follows the tasks of the farm year, heavy at ploughing, harvest and vintage and light in winter, and the rural units that carry it are stepped monthly with no count of days. A figure for a peasant's days worked a year is not a literal quantity and the ruleset does not use one.

### Wages

French wage series for this period are thin. Geremek (1968) is the main work on Paris wage-earners, and the ruleset should be checked against it. The starting values below are estimates converted from English wages around 1300 (Farmer 1988, borrowed from England) of about 1.5 pence sterling a day for an unskilled labourer and 3 pence for a skilled building craftsman.

- Unskilled labourer: 4 to 6 deniers parisis a day, starting at 5.
- Journeyman in a craft: 6 to 10 deniers parisis a day, starting at 8.
- Master mason or carpenter on a building site: 10 to 16 deniers parisis a day, starting at 12.
- Female servant, living in: food and lodging plus 10 to 20 sous a year (estimate).
- Apprentice: food and lodging, no wage; in some crafts the family paid the master a fee, see guilds below.

Summer wages on building sites were higher than winter wages, because the day was longer; the ruleset should pay daily wages by hours worked.

### Terms of hire

Each occupation states its terms of hire.

- By the year with keep: domestic servants, farm servants such as ploughmen, carters and shepherds on a demesne or a large farm, and the servants of religious houses. They live in the employer's household as resident dependants and receive food, lodging and a yearly money wage, hired at a term day such as St John or St Martin. A female servant in town starts at 10 to 20 sous a year with keep (estimate). The ruleset makes ploughmen, carters and shepherds hired by the year men, which is a simplification. Among the paid servants of English demesnes around 1300 they were mostly adult men, and women were at most about 6% of the servants whose pay in grain is known, mainly dairymaids and maidservants (Claridge and Langdon 2015, borrowed from England).
- By the term of an apprenticeship: apprentices, who receive keep and no wage for the years their statute sets (see Guilds).
- By the day: labourers, building workers, porters, carters without a team of their own, and harvest and vintage workers, hired each week for the days an establishment needs them. Journeymen in most crafts are hired by the day or the week, some by the year; the ruleset starts them by the day.
- By the year in money: officers of corporate actors, such as sergeants, receivers and clerks, and some masters employed by a lord or a church, such as a master mason on a long building campaign.
- By benefice: parish priests, canons and other clergy, who live on the income of an office in the church rather than on a wage.

Work paid by the piece, as for spinners and weavers put out to by drapers, is stylised as work by the day at a rate that matches the piece rate.

### Guilds

Large towns across Latin Europe had sworn craft guilds, such as the métiers jurés of Paris, the ambachten of Flanders and the arti of the Italian cities, with statutes, masters, journeymen and apprentices. Paris is the worked example. Its crafts in Boileau's register had their statutes registered with the king's prévôt, and had masters, journeymen (valets) and apprentices. The figures below are from Millett's (1915) digest of the Livre des métiers.

* There were 101 crafts in the register. About 30 were held in fief by royal officers, such as the king's panetier over the bakers and the marshal over the farriers, who sold the right to practise and took fines. At most 25 required a newcomer to buy the craft from the king.
* Apprenticeship ran from 4 years (rope-makers) to 12 (coral and shell bead-makers), and most commonly 6 to 8. Many crafts let the family shorten the term by paying the master: wool-weavers 4 years and 4 livres, 5 years and 3 livres, 6 years and 1 livre, or 7 years without payment. The general rule was 7 years with or without 20 sous.
* Masters were limited in how many apprentices they could take. About 40 crafts set no limit; mercers, fullers and silk-weavers allowed two; drapers, goldsmiths and rope-makers one, sometimes a second if the master's wife knew the trade.
* Each craft had wardens (jurés or prud'hommes), most commonly two or four, from one in a few small crafts to twelve for the bakers, usually serving a year. The typical method was election by the masters with confirmation by the prévôt, but in some crafts the whole community chose, in some the outgoing wardens named their successors, and in some the prévôt or the crown officer appointed them; the brass-shield makers chose none and took their cases straight to the prévôt (Millett 1915). The wardens inspected work and brought offenders before the prévôt. The ruleset gives each guild a number of wardens and a method of choosing them, including appointment by an outside actor.
* Fines for poor work or breaking the statutes were typically 3 to 10 sous, rising to 60 sous for adulterated spices, shared between the king (or the fief-holder), the craft and its confraternity.
* Entry fees for a new master were small in most statutes: 10 sous for silk-weavers and hose-makers, 5 sous for spicers.
* Most crafts owed the guet, the night watch, about once every three weeks, from curfew to sunrise. Some crafts were exempt, as were men over 60.

Guilds regulated quality and hours more than price. Price regulation fell on food: bread, wine and meat. The ruleset should express a guild as a corporate actor attached to one or more occupations, with:

- an entry fee and a term of apprenticeship, with a fee for shortening it;
- a limit on apprentices per master;
- a rule on night work;
- a schedule of fines, divided among recipients;
- a duty of watch, a labour levy in nights per member;
- wardens as offices.

In the reference town most trades were not sworn. They worked under the lord's or the commune's general rules on markets and weights. The ruleset should allow a town with no guilds, or with only the food trades regulated.

### Institutional households

* Religious houses: monasteries, priories, houses of canons and, from the thirteenth century, the friars, in town and country across the region. A priory in the reference town may have 5 to 20 monks or canons with servants; a great abbey in or beside a city, tens to a hundred or more. In Paris, the worked example, the great abbeys of Saint-Germain-des-Prés, Sainte-Geneviève and Saint-Victor, the priory of Saint-Martin-des-Champs and the house of the Temple each held tens to a hundred or more members and servants (estimate). They are corporate actors with lordships, censives and tithes, as well as households.
* Hospitals: most towns of any size had one or more hospitals, founded by a bishop, a chapter, a lord, the town or a confraternity, which took in the sick poor and travellers; large cities also had houses for particular groups, such as the blind. Leper houses stood outside most towns; Louis VIII's testament of 1225 left legacies to some 2,000 leper houses in the kingdom of France. A hospital is an institutional household whose members arrive sick and leave well or dead, paid for by endowments and alms, with its founder or a chapter as the corporate actor that runs it. Paris is the worked example: the Hôtel-Dieu beside Notre-Dame, run under the chapter, took in the sick poor, and the Quinze-Vingts, founded by Louis IX around 1260, housed 300 blind.
* A garrison: a town with a castle has paid men under a castellan, kept as an institutional household of the lord; the reference town's castle may hold a castellan with 10 to 30 sergeants (estimate). A prince's capital need not have a large garrison, and its policing may fall to a paid watch of sergeants together with the householders' watch (see Military service). Paris is the worked example: it had no large garrison; the Louvre, built by Philip Augustus around 1190 to 1202, held the royal treasury and prisoners; and the city's policing was the royal guet of mounted and foot sergeants under the chevalier du guet, together with the guet of the crafts (Cazelles 1972).
* A court: the household of a ruling prince, kept by the prince as a corporate actor, with the great officers of the household (in France the seneschal, butler, chamberlain, constable and chancellor, whose offices Baldwin 1986 describes under Philip Augustus), the departments that feed, clothe, house and carry it, servants, a guard, chaplains and the clerks of the household and chamber. Its members draw keep and wages from the actor; the prince's family is a household of its own (see Classes). Sizes are estimates: a king's court around 1300 of 200 to 500 people with several hundred horses, a duke's or count's of 50 to 200, and a bishop's or great abbot's of 20 to 100. The court travels, so it is present in a town only part of the year (see The travelling court).
* Colleges of a university, in a university town such as Paris, Oxford, Bologna or Montpellier, with Paris as the worked example: the first college, the Dix-Huit, was founded in 1180 for eighteen poor clerks; the Sorbonne was founded in 1257 for a small community of theology students. Students numbered in the low thousands in the thirteenth century; most lodged in rented rooms in the Latin quarter rather than in colleges (estimate; numbers are disputed). A college is an institutional household with a fixed number of places and an endowment.

## Classes

A class is a household's social standing. It governs the household's dwelling, consumption, make-up and ladder of wants, and it is separate from status, which is legal standing: a cleric may be a poor student or a bishop, and a burgess a labourer or a merchant. The ruleset has seven classes, covering town and country, each defined by the occupations and tenures of its households or by the lack of them. They are stylised for Latin Europe in the period; their figures are estimates calibrated on the Paris basin and the reference town, using the wages, rents and holdings elsewhere in this sketch. Incomes are for a household fully employed or with its full holding, as a check, since the simulation pays wages for the days a worker is hired.

The classes, in order of precedence from lowest to highest:

1. The destitute. Defined by the lack of an occupation or holding: beggars, vagrants, the sick and old without kin, widows and orphans without support, and those who have lost work and dwelling. Income: alms and odd days of work. Wealth: none. Dependants: none. Dwelling: a bed in a lodging house, a place in a hospital, or none. Where: outside the walls, in the faubourgs, by hospitals, bridges and church doors. Share of households: about 5% in the reference town and 10 to 15% in a large city, most of them below the threshold of the taille rolls (estimate; the 1292 roll leaves out those too poor to pay, Géraud 1837).
2. Labourers and servants. Day labourers, porters, water-carriers, carters without a team, married servants living out, and in the country the cottagers (manouvriers in northern France) who hold a house and a garden or less than about 1 ha and live by wage work. Income: 4 to 6.5 livres parisis a year at 4 to 6 deniers a day, fully employed. Wealth: a few livres in goods. Dependants: rarely any. Dwelling: a room, sometimes a floor, rented; in the country a cottage. Where: back lanes, outer wards, faubourgs and near river ports. Share: about 25% in the reference town and 30 to 35% in a large city.
3. Smallholders. Peasant households whose holding, about 1 to 4 ha, feeds them only in part, so that they also work for wages at harvest and vintage. Income: part of their food from the holding and 2 to 5 livres in money (estimate). Wealth: the holding, a cow or a few sheep and pigs, tools. Dependants: rarely any. Dwelling: a whole cottage with a yard. Where: villages and the edges of a town. Share: about 15% in the reference town and almost none in a large city.
4. Artisans, small traders and lesser clerks. The crafts, shopkeepers, innkeepers and carters with their own team, and the unbeneficed clergy, chaplains, scribes and students, who live on a modest income whatever their status. Grades: apprentice, journeyman and master in the crafts, which the guild's statutes govern where there is a guild. Income: a journeyman 6.5 to 11 livres a year at 6 to 10 deniers a day, fully employed; a master of a common craft 10 to 40 livres from his workshop (estimate). Wealth: tools and stock, and for many masters a house. Dependants: a master keeps one or two apprentices and sometimes a servant; journeymen lodge with a master or alone. Dwelling: for a master, a small house or a floor with the workshop or shop on the street, or a whole house for one who has grown rich (estimate); for a journeyman or clerk, a room or a bed. Where: on the frontage of the streets of their craft and in the market quarter. Share: about 35% in the reference town and 38 to 43% in a large city.
5. Substantial peasants. Peasants with a plough team and a holding large enough to feed the household and sell a surplus, about 10 ha or more, who often also farm a lord's demesne or a tithe: the laboureurs of northern France. Income: 10 to 40 livres a year from sales of grain, wine and animals (estimate from the holdings and prices in this sketch). Wealth: the team, stock, stored grain, and the holding. Dependants: one to three farm servants hired by the year. Dwelling: a whole farmhouse with barns and yard. Where: villages, and a few on the edge of a town. Share: about 5% in the reference town and none in a large city.
6. Notables. Merchants such as drapers, mercers, spicers and grain and wine merchants; masters of the first-rank crafts such as goldsmiths; professionals such as notaries, physicians and men of law; the middling officers of a lord, a prince or a town; and the beneficed parish clergy. Income: 40 to 400 livres a year (estimate). Wealth: houses, stock, rentes, sometimes land, from a few hundred to a few thousand livres (estimate). Dependants: one to four servants, apprentices, clerks or factors. Dwelling: a whole house, often a large one, with the business below. Where: the main streets and the market quarter. Share: about 12% in the reference town and 10 to 12% in a large city.
7. The great: the ruling family, the nobility, the great clergy and the patriciate. The family of the ruling prince; the noble households, which hold fiefs, from dukes and counts to knights; bishops, abbots and canons of cathedral chapters; and the leading merchant families that hold a town's offices and live on rentes and land as well as trade. Grades, which order precedence within the class, from highest: royal (the ruling prince's family and the princes of his blood), great lord (dukes and counts), prelate (bishops, abbots and cathedral canons), noble (barons, knights and squires), and patrician. Income: from about 50 livres a year for a poor knight to thousands for a bishop or a great abbey (estimate). Wealth: lands, lordships, houses, rentes and plate. Dependants: households of several to many tens of servants, clerks and retainers. Dwelling: a great house with a courtyard (hôtel), a cloister or close, or a castle. Where: large plots near the cathedral, the castle or the main square, and on their estates. Share: 2 to 3% in the reference town and 1 to 2% in a large city.

All shares of households are estimates. The 1292 taille roll of Paris records occupations and assessments for the taxable households of a large city (Géraud 1837) and is the source to calibrate the shares of classes 2, 4, 6 and 7 against; it undercounts classes 1 and 2. The ruleset gives the shares for a settlement as a whole and not for the places named under Where, so in a run a household looks for a home anywhere in it.

The ruler is placed in three parts. The ruling prince, whether king, duke or count, is a corporate actor, the prince or the Crown (see Taxation and transfers): it holds the palaces and the domain, collects the revenue, and pays for its court by its own spending rule rather than a ladder of wants. The prince's family is a household of the great class at the royal grade, which gives it its precedence, living in a palace the actor holds. Princes of the blood who keep their own great house in a city are households of the great class at the same grade, with their own servants and income. The court, the officers and servants who serve the prince, is an institutional household kept by the actor (see Institutional households). The Capetian king at Paris is the worked example: the royal family lived in the palace on the Île de la Cité, which the Crown held, and princes of the blood, such as the counts of Artois and of Valois, kept hôtels in the city.

Ladders of wants. A household spends on needs first, then climbs its class's ladder as far as its money goes:

- The destitute and labourers: bread, then fuel, salt and rent, then wine or ale, then pulses and a little meat, then clothing and shoes.
- Smallholders and substantial peasants: seed and rent, dues and tithe, then bread and pottage grains, salt and fuel, then iron tools and animals, then clothing, then land.
- Artisans and lesser clerks: bread, rent and fuel, then wine or ale, meat and fish, then clothing and shoes, then the tools and stock of the trade, then household goods such as pottery, pewter and linen.
- Notables: the above in larger amounts, then fine woollen cloth and furs, spices and sugar, wax candles, servants, then plate, rentes and houses.
- The great: all the above, then silk cloth, plate and jewellery, books, horses, a following of servants and retainers, building, and alms and foundations.

How class is fixed. In this ruleset a household's class is set by the occupation and tenure of its head, re-evaluated yearly. A widow who carries on her late husband's craft or holding keeps its class. Wealth can move a household: a notable household whose wealth passes a threshold and that holds a town office or lives on rentes enters the patriciate (starting at 1,000 livres of wealth, estimate), and a household with no occupation, no holding and less money than a month's bread falls into the destitute, leaving it when it finds work or a holding. Nobility and the clergy are entered by birth and by ordination, and are statuses, not classes: a noble household is in the great class whatever its wealth, and a cleric's class follows his benefice, so a bishop is among the great, a parish priest among the notables, and an unbeneficed chaplain or student among the lesser clerks.

Precedence and wealth diverge in cases the period offers, and the ruleset keeps them apart:

- A poor knight with a small fief takes precedence over a merchant many times richer.
- A parish priest on a modest benefice ranks with the notables, and a student or chaplain who is poorer than a journeyman is still a cleric.
- A rich merchant ranks below the nobility, and enters the great class only through the patriciate, where his grade still ranks below a noble's.
- A notary or physician ranks with merchants who may earn several times as much, and above a master of a common craft who may earn more.

Bands of wealth. Each class falls in one of three bands, which the buildings built for its households have. The bands are judgements from the incomes and wealth given above, not from precedence:

- Rich: the great, and the notables, who have 40 to 400 livres a year and from a few hundred to a few thousand livres of property. A poor knight, with about 50 livres a year, has as much as a lesser notable.
- Middling: the artisans and the substantial peasants, since a master of a common craft and a peasant with a plough team both have 10 to 40 livres a year.
- Poor: the labourers and the destitute, and the smallholders, whose holding feeds them only in part and who have 2 to 5 livres a year in money, no more than a labourer earns.

The actors that keep up buildings of their own have a band too:

- Rich: the Crown, a lord, a commune and a chapter. A lord's family is among the great, and the Crown's revenue is far above his. A commune raises about 25 livres a year from a town of 100 households, some 400 people, by the ruleset's taille and excise, so about 125 to 310 from the 2,000 to 5,000 people of the reference town, which is a notable's income (estimate). The canons of a cathedral chapter are among the great.
- Middling: a priory and a parish. The ruleset gives a priory of eight members about 13 livres a year in rents and alms, so one of 5 to 20 has about 8 to 32 at the same rate, a master craftsman's income (estimate). The ruleset gives the parish the tithes but no figure for their yield, so its band is a guess. A great abbey was far richer than a priory, so a ruleset with one would give it a kind of its own.

The merchants of the water, the guilds and the confraternities have none, since the ruleset gives them no building to keep up.

## Tenure

The tenures, levies and obligations in this and the next two sections are stylised forms of those found across Latin Europe in the period. Each is given in its general form, with its parameters and the range they take across the region, and with the Paris basin as the worked example and the source of starting values. Regional variants that change the mechanism are named as variants. The names are those of northern France, with equivalents elsewhere where they help in reading sources.

### Kinds of tenure

* Hereditary tenure for a fixed rent (censive). The common tenure of ordinary land and houses in town and country: the tenant holds a parcel from a lord in return for a small fixed annual payment in money, the cens, which recognised the lord's lordship more than it rented the land. The tenure is heritable and saleable, but a sale pays the lord a fee, a share of the price. Parameters: the cens per parcel, its term, and the fee on sale. Its forms across the region include the censive of northern France and the emphyteusis of the south and Italy. In the Paris basin the cens was often a few deniers per arpent (about 0.34 ha) or per house, and the fee on sale, the lods et ventes, was one-twelfth of the price under the later custom of Paris, with the thirteenth-century rate varying. Because the cens was fixed in money, inflation had made it light by 1300, and the real burden of land lay in surcharges, the champart and rentes (Fourquin 1964).
* Customary tenure with labour services. A variant of the hereditary tenure in which the tenant owes regular labour on the lord's demesne as well as rent. It is the villein tenure of England, where the labour could be several days a week; around Paris labour services were light (see the corvée below).
* Burgage. The urban variant: a house in a chartered town held for a fixed money rent to the lord, freely sold, under the town's court, with a lighter fee on sale or none. It is burgage in England and bourgage in Normandy, and many communes held their houses on similar terms.
* Fief. Noble tenure held for homage and service, chiefly military service (see Military service). A fief pays relief on inheritance by a collateral heir and, in northern France, a quint, one-fifth of the price, on sale. Fiefs are held by actors and by noble households and rarely change hands in the simulation.
* Allod (alleu). Land held of no lord, free of cens. Rare in the north, where the maxim "no land without a lord" prevailed in practice, and common in the south, in Languedoc and Provence. The share of allodial land is a parameter of the region; in the Paris basin it is close to none.
* Lease (bail, farm). Land or houses let for a term of years at a money rent or a fixed rent in grain. Parameters: term, rent, and who supplies stock and seed. Leases of three, six or nine years, matching the three-field rotation, were common in the Paris basin by 1300 (Fourquin 1964), and houses and rooms in Paris were let by the year or the term.
* Sharecropping lease (métayage). A lease in which owner and tenant share the crop, often half and half, with the owner providing part of the stock or seed. It was more common south of the Loire and in Italy, where the mezzadria spread in Tuscany, and appears late in the period in the Paris basin. The ruleset supports it but does not use it by default in the north.

Serfdom is a status of person rather than a tenure (see Statuses of person), but land held by serfs often owed heavier dues. The ruleset keeps tenure and status separate, and lets a levy depend on both.

The champart is likewise not a tenure but a charge attached to a holding, usually one held by hereditary tenure that also pays cens: the tenant gives the lord a share of the harvest in sheaves, taken in the field. It was called terrage or agrier in other parts of France. Commonly between one-sixth and one-twelfth of the crop (Duby 1968; Fourquin 1964), and it weighed most on newly cleared land. Unlike the sharecropping lease, it gives the lord no part in supplying seed or stock. It is described with the other dues under seigneurial dues.

### Common rights

Households hold rights of use over land they do not hold: common pasture on the fallow, the stubble after harvest and the waste; the gathering of firewood and timber in woods; and pannage, the feeding of pigs on acorns and beech-mast in the woods in autumn, usually for a due to the lord of the wood. Each right is held by a set of households, often a village community, over land that belongs to a lord or to the community, in a season, for a due in money or in kind. Parameters: who holds it, over what land, in what season, how many animals or how much wood, and for what due. The rights matter to the ruleset's cattle, sheep, pigs and firewood, and their loss to enclosure or a lord's reserve takes those from households.

The Charter of the Forest of 1217 is a period example from England: it saved common of pasture to those accustomed to it in woods taken out of the royal forest, and let every free man agist his own wood in the forest and take its pannage (Charter of the Forest 1217, clauses 1 and 9). In the Paris basin the starting values are estimates: common pasture on the fallow for every household of the village, and pannage for a small due per pig.

### The seigneurie

A seigneurie, or lordship, combines some or all of:

- a demesne, whose produce goes to the lord's granary or to market;
- tenures held by tenants, paying cens and sometimes champart;
- the banalités, the lord's monopolies of mill, oven and press;
- justice, with its fines;
- tolls on its roads, bridges and markets;
- sometimes the tithe, if the lord is an abbey or chapter, or if the tithe was enfeoffed to a lay lord.

Parameters: which rights the lordship holds, the share of its land in demesne, and how the demesne is worked: by labour services, by hired labour, or leased out. English demesnes were often worked in part by villein labour. By the thirteenth century the large ecclesiastical lords of the Paris basin leased much of their demesne to farmers for money or grain rather than working it themselves (Fourquin 1964), and that is the ruleset's default. In the simulation a seigneurie is a corporate actor holding a set of rural units or parcels with these rights, and a demesne is an establishment it runs or leases.

### Who owned urban property

A small town usually had one lord, or a few. A large city was divided among many lordships, each collecting cens and fees on sale from its houses and holding its own justice over them, so the ruleset expresses a city as a patchwork of lordships over parcels, each with its rates, rather than one landlord.

Paris is the worked example. The king held the largest censive; the bishop, the chapter of Notre-Dame, the abbeys of Saint-Germain-des-Prés, Sainte-Geneviève and Saint-Martin-des-Champs, and the Temple each held large ones, and smaller lords held the rest (Friedmann 1959; Cazelles 1972).

Within a lordship, a house was usually owned by a burgess, who might live in it and let rooms, or let it entire. In the reference town, most houses are owner-occupied, with some rooms let; in Paris a large share of households rented (estimate; Roux 2003 discusses the Paris rental market).

### Dwellings and rents

A dwelling is a kind of building and a share of it: a bed in a lodging house, a room, a floor, or a whole small house, house or great house. Each class seeks the dwellings listed under Classes, and the ruleset gives a rent for each share in each kind of town. Paris supplies the starting values, as estimates to be refined from Roux (2003) and the Paris censiers:

- a bed in a lodging house in Paris: an obole to a denier a night (estimate);
- a room let in Paris: 10 to 30 sous parisis a year;
- a floor of a house in Paris: 1 to 2 livres parisis a year (estimate);
- a small house in Paris: 2 to 6 livres parisis a year;
- a large house of a merchant or officer in Paris: 10 to 40 livres parisis a year;
- a house in the reference town: one-third to one-half of the Paris rent for the same size.

### Rentes

A rente is a perpetual annual payment secured on a property and sold for a capital sum: the buyer paid cash now and received the rente every year from whoever held the property. It was how the period lent at interest without the name of usury, across the region: the rente of France, the Rentenkauf of Germany and the rent-charge of England. Many Paris houses carried several. Rentes were sold at around 8 to 12 times their annual value (estimate from the later "denier dix" and "denier douze"). The ruleset expresses a rente as a charge on a parcel or dwelling, payable at the terms to a named actor or household, which passes with the property.

## Taxation and transfers

Every levy is written as who gives what to whom, on what base, at what rate, when, and how it is collected.

### Seigneurial dues

These are the dues a lordship takes, in the general form and with their range and Paris-basin starting values.

* Cens: the tenant of a hereditary tenure pays the lord a fixed amount per parcel, yearly at a term (St Rémi or St Denis in the Paris basin, Michaelmas in England), collected by the lord's receiver at a set place; failure incurs a fine.
* Fee on sale: the buyer of a parcel pays the lord a share of the price at each sale (about one-twelfth in the Paris basin).
* Champart: the tenant gives the lord one-sixth to one-twelfth of the harvest of the parcel, at harvest, taken in the field by the lord's agent before the tenant carts any of the crop; the lord carts it to his granary.
* Banalité of the mill: tenants bound to the lord's mill give its owner (the lord, or the miller who leases it) a share of the grain ground, from one-twelfth to one-twentieth, starting at one-sixteenth (estimate). The obligation was general in France; in England it was the suit of mill.
* Banalité of the oven: households bound to the lord's oven give its owner bread or money, roughly one loaf in sixteen to twenty-four, at each baking (estimate). It matters in villages and small towns; Paris bakers had their own ovens.
* Banalité of the press: wine-growers give the press's owner a share of the wine pressed, at the vintage.
* Labour services (corvée): tenants give days of labour, with their animals if they have them, to the lord's demesne. The range is wide: a few days a year at ploughing and harvest around Paris, where by the thirteenth century corvées were often three to twelve days a year and many were commuted to money (Fourquin 1964), up to regular weekly work on villein holdings in England. The ruleset starts at the Paris-basin values.
* Taille seigneuriale (tallage in England): the lord's tax on his men. For serfs, at the lord's will. For free villages, a fixed annual sum agreed in a charter (taille abonnée), apportioned among households by assessors from the village according to their wealth.
* Personal incidents of serfdom: described under statuses of person.
* Tolls: see the prince's taxes below, since lords and princes levied them in the same way.

### The tithe

The tithe was owed throughout Latin Europe, and its form changes little across the region.

* Who gives: every cultivator of the parish, free or not, lay or not, except some privileged orders on their own demesnes.
* What: the great tithe on grain and wine; the small tithe on vegetables, flax and young animals; the novales on newly cleared land.
* Rate: nominally one-tenth, in practice often less. In the Paris basin it was between one-eleventh and one-thirteenth and sometimes lower (Duby 1968; Fourquin 1964). Start at one-twelfth.
* To whom: in principle the parish priest. In practice many tithes had passed to abbeys, chapters and bishops, who paid the priest a portion (the portion congrue, a fixed allowance) and kept the rest; this was the usual case in the Paris basin. Some were held by laymen as enfeoffed tithes, which the Lateran Councils of 1179 and 1215 pressed laymen to give back to the church, and many did by gift or sale.
* When and how: at harvest, in the field, before the crop was carried. The tithe-holder's agents counted the sheaves and took every tenth (or twelfth) to the tithe barn. Tithes were very often farmed: the holder auctioned the year's tithe of a parish to a local man before harvest for a fixed sum in grain or money, and the farmer bore the risk of the harvest.
* Order with the champart: the tithe was taken first, then the champart from what remained.

The tithe applies identically in the reference town's fields and in a city's hinterland. The grain is credited at collection, in the field, to whoever is entitled to it that year: the tithe-holder, a lay holder of an enfeoffed tithe, or the farmer who bought the year's tithe, who pays the holder the agreed sum separately, in money or grain, on the farm's terms. It goes first to the tithe barn of the parish, and reaches a granary in the city, or a market, only by carriage like any other grain. Through it a share of the region's grain passes into the hands of churches, many of them in the city, which is one of the routes by which the city was fed.

### Town taxes

A self-governing town raises its own revenues, in three general forms:

* A direct tax: the town's taille, owed by burgesses and apportioned by sworn assessors according to each household's wealth, at a rate set each year by the town's officers to meet its needs (often a few deniers per livre of assessed wealth). Clerics and nobles claimed exemption. Italian communes assessed it on a register of wealth, the estimo.
* Excises: buyers or sellers pay the town on goods sold, above all on wine and ale sold retail, a few deniers per muid of wine (about 268 litres) or per livre of value, collected at the tavern and the market. Excises were often farmed. Some towns relied on them more than on direct taxes, such as the Flemish towns with their excises on drink and the Italian communes with their gabelles.
* Tolls and market dues at the town's gates, bridges and market, where the town rather than a lord holds them.

A town spends on its offices, the upkeep of walls, gates and the market hall, its debts, payments to the prince for its charter and in place of military service, and gifts. Many towns fell into debt. In the royal domain of France, so many communes were in debt by the mid-thirteenth century that Louis IX's ordinances of the 1250s and 1260s required them to elect their mayors each autumn and render their accounts at Paris each November (Petit-Dutaillis 1947). The ruleset's deficit rule for a town lets arrears grow until a superior actor intervenes.

The form of town government varies by region, but the mechanism is the same: a corporate actor with offices, revenues and a deficit rule.

- Commune: a sworn association of burgesses with a mayor and jurés or échevins, the usual form in northern France and Flanders. The reference town is a commune by default.
- Consulate: a town governed by elected consuls, the usual form in Languedoc, Provence and Italy.
- Lord's town: a town without self-government, run by the lord's officer, such as a prévôt or bailiff, which raises no taille or excise of its own. Paris is a variant of this, described under corporate actors below.

### The prince's taxes

The prince is the king, or a duke, count or bishop with the powers of one in his territory, and in the simulation is a corporate actor, the Crown in a kingdom, distinct from his family's household (see Classes). His revenues take these general forms; the king of France supplies the worked examples.

* Domain revenues: the prince's local officer (prévôt or bailiff in France, sheriff in England) collects the prince's cens, tolls, fines of justice and market dues in his district. These offices were often farmed to the highest bidder for a term, which is the medieval case of tax farming, expressed with the same mechanism as the tithe farm. In France the prévôtés were farmed until the mid-thirteenth century, when Louis IX made the prévôté of Paris a salaried office, first held by Étienne Boileau (Baldwin 1986; Cazelles 1972).
* Tolls (tonlieu, péage): sellers or carriers pay per load brought to market or carried past a point on a road, bridge or river. Rates are given per kind of carriage or per good. The Paris rates in Boileau's register are the starting values: 4 deniers per wagon, 2 per cart, 1 per pack animal, an obole (half a denier) per man carrying (Millett 1915). River tolls on the Seine were levied by the king and by lords along the river, per boat or per load.
* Feudal aids: a payment from vassals and towns in fixed cases: the knighting of the prince's eldest son, the marriage of his eldest daughter, his ransom and, in France, crusade. The 1313 Paris taille was levied for the knighting of the future Louis X (Michaëlsson 1951).
* Lump sums from towns: a sum owed by a town to the prince, for a grant, for a charter, in place of military service, or in place of a tax, apportioned among the town's households by assessed wealth by assessors drawn from the town. It is the same mechanism as the taille abonnée and the town's taille. When Philip IV imposed a sales tax of a denier in the livre (the maltôte) in 1291 to 1292, Paris compounded for it with a lump sum paid over several years, raised as a taille assessed on households; the rolls of 1292 to 1300 are its record (Strayer 1980).
* Taxes on property: a fraction of each household's property or movable goods, such as the French hundredth and fiftieth of 1295 and 1296 (Strayer 1980) and the English taxes on a fraction of movables. They are rare events, and a scenario could trigger them.
* Sales taxes: a share of the value of goods sold, such as the maltôte of a denier in the livre.
* Payments by crafts: in Paris, members of certain crafts gave the king a yearly payment, the hauban, commuted from a muid of wine (about 268 litres) to 6 sous for bakers and butchers and 3 sous for many others, in return for relief from other dues (Millett 1915). It is a variant of a fixed payment by members of a guild.
* Compulsory purchase (prise): the prince's officers take supplies for his household, his castles or his army, such as grain, wine, livestock, fodder and carts, from producers and merchants at a price they set, below the market's, and often paid late. The payer is whoever holds the goods where the officers come; the beneficiary is the prince's household or army; the trigger is the prince's residence nearby or a campaign. Parameters: goods, quantity, price as a share of the market price, delay of payment, and where the goods are delivered.
* Hospitality (gîte): towns, abbeys and bishops owe the prince, and many lords, lodging, food and fodder for him and his following when he passes, in kind, for a set number of days, and often commuted to a fixed yearly sum. Parameters: who owes, how often, for how many people and days, and the commutation price. It differs from the prise in being owed in kind with no price at all.

### The travelling court

A prince's court still travelled in this period, between his palaces, castles and the abbeys and towns that owed him lodging, though capitals were becoming its usual seat. In the capital the court is a standing institutional household and a steady source of demand. In any other town its arrival is an occasional event: for its stay, the town's market faces the demand of the court's people and horses, the prince's officers take supplies by the prise, and the town, its abbeys and its bishop owe lodging, food and fodder by the gîte or pay its commuted sum. Parameters: which towns the court visits, how often, how long it stays, how many people and horses come, and which hosts owe the gîte. Starting values are estimates: a town with a royal residence or on a main royal road is visited a few times a year for a few days to two weeks; another town of the domain, once in several years; a travelling royal court around 1300 brings 200 to 500 people and several hundred horses. The Capetian kings are the worked example: Paris became their usual seat under Philip Augustus and his successors (Baldwin 1986; Cazelles 1972), and they moved between the palace in Paris and residences and abbeys in the Paris basin, such as Vincennes, Saint-Germain-en-Laye, Compiègne and Senlis.

### Guild fees and fines

Covered under guilds: the purchase of the craft (to the prince or the fief-holder), entry fees, fees for shortening an apprenticeship (to the master), fines shared among the prince, the craft and the confraternity, and the duty of watch.

### Corporate actors and their offices

The kinds of corporate actor are general. A market town such as the reference town has:

- the lord (the prince through his local officer, or a count, bishop or abbey): the lord's officer, sergeants, receiver, miller and oven-keeper (as lessees);
- the town government, if any: in a commune, a mayor, jurés or échevins (typically 12 to 24), clerk, sergeants and gatekeepers; in a consulate, consuls and their council;
- the parish: priest, churchwardens (marguilliers);
- the priory or chapter: prior or dean, cellarer, tithe-farmers;
- the hospital and leper house: master, brothers and sisters;
- confraternities: masters, with feasts and alms;
- guilds, if any: wardens.

A large city has more of each, and Paris, the worked example, adds:

- the Crown, a corporate actor holding the palace on the Île de la Cité and the domain, keeping the court as an institutional household when it is in Paris, and with its officers: the prévôt of Paris at the Châtelet, auditors, sergeants, the chevalier du guet and the royal watch, receivers of the domain, and the crafts' fief-holders;
- the bishop of Paris, with his own censive, justice and prévôt;
- the chapter of Notre-Dame, holding censives, tithes and the Hôtel-Dieu;
- the great abbeys and the Temple, each a lord of its own quarter;
- the marchandise de l'eau: the prévôt des marchands and four échevins, attested from the 1260s, sitting at the Parloir aux bourgeois, with the river monopoly, the city's weights and measures, and some public works (Bove 2004);
- 101 crafts with their wardens;
- the university and its colleges;
- the parishes and their confraternities.

Paris had no commune. Its municipal functions were split between the king's prévôt and the merchants of the water, so the ruleset must allow a city whose municipal duties are held by a prince's officer and a merchant body rather than by a commune or consulate.

Each kind of corporate actor has a rule for its surplus and one for its deficit, so that every actor's money circuit closes. The starting rules are estimates:

- A lord spends a surplus on its household, building and the purchase of rentes, and meets a deficit by selling stored grain, then by running arrears with its creditors, then by selling rights or land.
- The prince pays for his court, and an allowance to his family's household, as a fixed charge before anything else, then spends a surplus on building, war and gifts, and meets a deficit by borrowing from merchants and, past a threshold the scenario sets, by an extraordinary levy such as an aid or a tax on property.
- A town spends a surplus on its walls and works and on paying down debt, and runs arrears in deficit until a superior actor intervenes, as above.
- A church body (chapter, abbey, priory or parish) spends a surplus on building, alms and a reserve of grain, and meets a deficit by cutting alms and building, then by selling rentes or land.
- A farmer of a tithe, toll or excise keeps what he collects above the sum he owes. A shortfall comes from his own household's money; what he cannot pay becomes arrears to the holder, who takes the farm back at the next term.
- A hospital or confraternity spends its endowment income and alms on its members and on relief, and in deficit admits fewer and gives less.
- A guild spends its fees and fines on feasts, alms and its confraternity, and meets a deficit by a levy on its masters.
- Public works, such as walls, bridges and paving, are charged to their holder's account. Upkeep that is not paid accumulates as decay of the work rather than disappearing.

## Settlements and their growth

A settlement's plan and its rank were made by several actors, each deciding part of it for its own revenue or safety. A settlement's rank is not a separate quantity but the bundle of rights it holds: the dues its households owe, the offices it may fill, the justice it has, and its market and fair days. A settlement moves up by acquiring rights from those who hold them, and the ruleset expresses each stage below as such a bundle.

### Who decided

* The founding lord, lay or ecclesiastical, held the land and decided whether to settle it, where the streets and lots went, the size of a lot, and the dues and customs offered to settlers. Lots were laid out in a standard unit so that each paid the same cens and the same customs, such as a house plot with an arpent of land. The lord paid for the clearing, the church, his own house and the mill and oven, and gave up the dues and arbitrary exactions the charter forbade. In return he gained cens, the champart or terrage on the new fields, the profits of the mill and oven, tolls, justice, and the fees on sale as lots changed hands (see Tenure and Seigneurial dues). Suger, abbot of Saint-Denis, records that he founded a village at Vaucresson, built a church and a house there and had a carrucate of waste ploughed, that it had about 60 hôtes, settlers on new holdings, and that more would come if anyone took them in; and that after he restored the village of Villaines its revenue rose from about 20 livres a year to 100 or 120 (Suger, De administratione).
* The prince granted or confirmed what a lord could not grant alone: market and fair rights, a commune, and freedom from tolls across his domain. He gained payments for each grant, the towns' contingents and lump sums (see The prince's taxes and Military service), and towns that looked to him rather than to their lord. As a lord he also founded settlements on his own domain, as Louis VII did with the customs of Lorris (see below).
* Church lords, bishops, chapters and abbeys, held much of the land around towns and many towns themselves, and their seat was usually the centre of the town. They differed from lay lords in two ways that mattered to growth: they never died, so no succession or minority gave the townspeople an opening, and their property was the church's, which the holder was bound not to give away. Both made them slower than lay lords to sell rights, and readier to try to take back what they had sold.
* Partners in paréage. A paréage was a contract by which two lords held a lordship jointly and shared its revenues, often a lay lord and a church or a lord and the prince. It was the usual way of founding a bastide: the local lord or abbey supplied the land, the prince his authority and protection. Monpazier was founded in 1285 by Edward I, as duke of Aquitaine, with the lord of Biron, who supplied the land; Hastingues in 1289 by Edward I with the abbey of Arthous.
* The lord's officers. The prévôt, or in a village a mayor (maire) appointed by the lord, allotted lots, collected the dues and held the lord's court. Under the law of Beaumont the mayor swore loyalty to the lord and answered for the town's rents and revenues. The officers' interest was their own: a farmed office profited from every fine and due collected (see Domain revenues under The prince's taxes).
* The locator. In the German settlement of the lands east of the Elbe, which falls within the ruleset's scope of Latin Europe, a lord commonly contracted with a locator to found a village or town. The locator recruited the settlers, surveyed the land into standard holdings (Hufen), and saw the settlers through the first years. He was paid not in money but with a larger holding that owed little or no rent, the office of village mayor (Schultheiß or Schulze) with a share of its court's fines, and sometimes the right to build a mill or keep a tavern. He bore the risk of failing to fill the holdings, and the lord gave up rent on the locator's own holding.
* The commune or consulate, once formed, took over some of the lord's decisions: it kept the walls and gates, paved and policed the streets and market, regulated building on the street, and raised its own taxes (see Town taxes and Water and public works). It did not as a rule take over the lord's cens or his ownership of the land.
* The inhabitants, once settled, changed the plan more than its founder did. They divided lots by inheritance and sale, so frontages narrowed over generations, from the reference town's 6 to 10 m towards Paris's 4 to 8 m (see Numbers for plausibility and generation). They built on the backs of their plots, in yards and gardens, and let the new buildings. They built out over the street with stalls, steps, cellar entrances and upper storeys, and took over parts of the market place, against which the town or the lord's officer fined them or sold licences. They built outside the gates, along the roads, in suburbs (faubourgs) that lay outside the town's walls and often outside its charter, until a new wall took them in.

### From village to town

The stages below are the common ones in the Paris basin and northern France. They are not a ladder every settlement climbed: a settlement could be founded at any stage, skip stages, or never leave the first.

- Village under ordinary custom. A village of a seigneurie with no charter, whose dues are those of the lordship, including the arbitrary taille on serfs (see Statuses of person and Seigneurial dues).
- Village of franchise. A village whose lord granted a written charter of customs fixing its dues and limiting his exactions. Such charters were most often granted to attract settlers, to new villages or to old ones the lord wished to fill. The customs of Lorris, issued by Louis VII at Orléans in 1155, are the worked example: a householder paid 6 deniers of cens for his house and for each arpent of land; no one could take taille from the men of Lorris; they paid no toll on their own provisions; they owed corvée only once a year, to cart the king's wine to Orléans; they need go on campaign only if they could be home the same day; they could sell their property and leave; and a man who lived in the parish a year and a day unchallenged stayed free there (Customs of Lorris 1155). The customs were copied for many other villages (Prou 1884). The law of Beaumont, granted by William, archbishop of Reims, to his new settlement of Beaumont-en-Argonne in 1182, is the eastern example: each burgess paid a fixed cens for his house and his meadow, the fields paid terrage, the lord's ovens and mills took fixed shares, the inhabitants had use of the woods and waters, and they had jurés and a mayor serving for a year (from secondary summaries, not the charter's text). It became the model for the charters of most villages and towns of the region, in present-day France, Belgium and Luxembourg (Bonvalot 1884).
- Villeneuve. A new village founded on cleared or waste land, with standard holdings, a church and a charter, such as Suger's Vaucresson. It began at the stage of a village of franchise.
- Bourg or market town. A settlement with a weekly market and perhaps fairs, a market place and a halle, granted by the lord with the prince's leave. It drew in craftsmen and traders, and its houses were often held by burgage (see Kinds of tenure). The reference town is at this stage.
- Commune or consulate. A town whose burgesses had sworn an association and won offices, a court, and the right to tax themselves (see Town taxes). The commune was usually bought: from the lord, from the prince, or both.
- Cité. The seat of a bishop. It is a rank of the church, not of size: a small cité could be smaller than a large bourg, and no bourg became a cité by growing.
- Bastide. A planned town on a grid of standard lots around a market place, founded with a charter of customs that made its settlers free burgesses, often by paréage. Several hundred were founded in the south-west from the 1220s, by the counts of Toulouse, Alphonse of Poitiers, the kings of France and England and their partners; Beresford (1967) describes those of the English kings in Gascony. A bastide began at the stage of a market town.

A settlement moved up by a grant, a purchase or a foundation. A lord granted franchises to fill his land and raise its yield, a village or town bought them with a lump sum or a fixed yearly payment in place of the dues it was freed from (see the taille abonnée under Seigneurial dues), and trade made a market worth granting and a commune worth buying. Serfs in the Paris basin bought their freedom village by village from their lords in the mid-thirteenth century (see Statuses of person); communes bought their charters the same way.

Settlements stalled when the land was full or the market was taken by a neighbour, and failed when settlers did not come. A foundation whose lots stayed empty paid its founder little and could be abandoned; a commune in debt came under its superior's oversight (see Town taxes). The ruleset expresses decline as the reverse of growth: households leave, lots fall vacant and revert to the lord, and rights lapse or are taken back.

### Conflicting interests

* Liberties for money. A lord who sold a charter traded his arbitrary taille, his control over the town's government and the growth of his dues for a lump sum or a fixed payment now, in a money whose value fell (see Kinds of tenure on the cens). He gained a larger, richer town, whose market tolls, fees on sale and mill revenue grew with it. A lord short of money now had more reason to sell than one who expected to hold the town for generations.
* Church lords against communes. Laon is the example. Its clergy and nobles, with the bishop away, sold the townspeople a commune for large sums, under which the poorest would pay their customary servile due once a year and be free of all other exactions. The king, paid by the townspeople, confirmed it. The bishop, Gaudry, later paid the king to annul the commune he had sworn to, and in the rising that followed, in April 1112, the townspeople killed him (Guibert of Nogent, Monodiae, book 3). The king took money from both sides.
* The prince against lords. A prince who confirmed a commune in another lord's town gained the town's payments and loyalty at that lord's expense, and could sell the same lord the commune's suppression.
* Neighbouring markets. A new market took trade and tolls from older ones nearby, so the holders of existing markets opposed new grants. In England, borrowed here, a market set up within about 6⅔ miles (about 11 km) of an existing one could be challenged as a nuisance (Bracton, De legibus, vol. 3, p. 198 in Thorne's edition). The ruleset expresses a market grant as having a protected radius, a parameter of the region.
* The town against the lord's officers and the inhabitants. Encroachment on the street and market place earned the householder space and the lord or town fines or licence fees, at the cost of the traffic and trade that passed there.

## Military service

Military obligations take a few general forms across Latin Europe. Each is a duty to provide people, and sometimes horses, carts or ships, for a term when summoned, or to keep watch or guard. Almost every one could be commuted for money, and by the end of the period many were collected mainly as money. Parameters common to all: who owes, how many men of what kind, for how long, how often, and the price of commutation.

* Host service. A fief owes its lord service in the field with a set number of knights or mounted sergeants, at the holder's own cost for a customary term, commonly 40 days a year, and paid beyond it. In England it could be commuted as scutage, a payment per knight's fee.
* General summons. The prince may summon all free men of fighting age in an emergency (the arrière-ban in France). Philip IV used the arrière-ban largely to raise money from those who did not serve (Strayer 1980). The ruleset expresses it as a summons with a commutation price per household, scaled by wealth.
* Contingents of towns and abbeys. A town or religious house owes the prince a number of foot sergeants and carts when summoned, and a port may owe ships with their crews for a term, at its own cost or the prince's, raised from its households or paid for from its revenues. Philip Augustus's prisée des sergents, of about 1194, lists such quotas for the towns and abbeys of the royal domain (Baldwin 1986), and communal militias fought at Bouvines in 1214. The reference town owes tens of men (estimate). The Cinque Ports owed the English king 57 ships with their crews for 15 days a year; ships and sailors serving in this way are taken out of carriage and trade for the term.
* Arms. Households above a level of wealth must keep arms suited to it, as under England's Assize of Arms of 1181 (borrowed from England). This is the demand for arms and armour among burgesses.
* Castle guard. Tenants owe periods of guard at the lord's castle, often commuted to a yearly money payment by the thirteenth century.
* Watch and ward. Householders take turns at the night watch and at the gates, organised by the town, by its quarters or by its crafts. Parameters: who owes, how often, the hours, exemptions and the commutation price. Paris is the worked example: most crafts owed the guet about once every three weeks, from curfew to sunrise, and men over 60 were exempt (Millett 1915); the ruleset starts there.
* Garrisons and paid watches. A castle holds paid men under a castellan, kept as an institutional household; the reference town's castle may hold 10 to 30 sergeants (estimate). A large city may instead be policed by a paid watch of the prince or the town alongside the householders' watch. Paris is the worked example: it had no large garrison, and its policing was the royal guet under the chevalier du guet, together with the guet of the crafts (Cazelles 1972).

Watch, ward and castle guard are labour levies. Host service, general summons and the contingents of towns are military levies, with commutation into money.

## Water and public works

### Wells, fountains and the river

* Most town households drew water from wells, many of them private wells in courtyards, others public at street corners, where groundwater was shallow enough to reach. The ruleset starts with one public well per 200 to 400 people in town and private wells in 10 to 30% of houses (estimate calibrated on Paris and the reference town; there is no count of medieval Paris wells). The depth to groundwater is a fact of the town; in the Seine valley it was a few metres.
* Some towns had piped water from springs, built by religious houses, a lord or the town, feeding a few public fountains and the houses of their builders. The flows were small, so fountains served the neighbourhoods near them. Paris is the worked example: fountains were fed by aqueducts from the springs of Belleville and Le Pré-Saint-Gervais, built by the religious houses of Saint-Lazare and Saint-Martin-des-Champs in the twelfth and thirteenth centuries, and supplied a few public fountains on the right bank, such as the Fontaine des Innocents near the halles (Cazelles 1972). The left bank had no fountains until the seventeenth century. Their flows were perhaps tens to a few hundred cubic metres a day in total (estimate).
* In a town on a river, the river served those who lived near it and many who did not, through water-carriers. In Paris 58 appear as taxpayers in 1292 (Géraud 1837). The ruleset should express a water-carrier as a carriage service from the river to households, paid per draw.
* Wells near cesspits, cemeteries, tanneries and butchers' yards were fouled. This is the "foul a well" experiment, and the ruleset's contamination parameters should be set so that a well within 10 m of a cesspit is at risk (estimate).

### Walls

* Most chartered towns of any size were walled in this period, and growing cities built new circuits around their suburbs. A wall is built and kept by the town, the lord or the prince, or shared among them, and paid for from taxes, tolls and grants from the prince, such as the murage granted to English towns. Its length, area enclosed, towers and gates are facts of the town.
* The reference town's wall is perhaps 1.5 to 2.5 km around 20 to 40 ha (estimate for a town of 3,000 at 100 to 150 people a hectare). It is the commune's to maintain, from its taille and tolls.
* Paris is the worked example of a large city's wall. Philip Augustus walled Paris between about 1190 and 1215: the right bank first, then the left. The wall was about 5 km long, with about 70 towers and a dozen or so gates, and enclosed about 253 ha. The right-bank wall was paid for by the bourgeois on the king's order, the left-bank wall largely by the king (Baldwin 2010; Rigord as cited there).
* Walls are the largest public work in the ruleset and the main charge on a walled town's budget. The ruleset should give a wall an upkeep in money, stone and labour per metre per year, and gates a capacity in loads a day, so that a gate is a gateway with a toll.

### Paving

Larger towns paved their main streets and market places, and lesser streets were left unpaved. Paving was paid for by the town, the prince or the frontagers, sometimes from a toll granted for the purpose, such as the pavage of English towns. Paris is the worked example: Philip Augustus ordered the main streets paved in 1186, according to Rigord, at the expense of the bourgeois under the prévôt (Baldwin 2010), and by 1300 the main cross-routes were paved with sandstone blocks. The ruleset gives a paved street a lower travel time and lower contamination than an unpaved one, and charge its upkeep to the actor that paved it.

### Bridges

The crossings of a river and their holders are facts of the town and can change within the period. Paris is the worked example, dated. Until 1296 it had two bridges, the Grand-Pont to the right bank and the Petit-Pont to the left, both carrying houses and with mills beneath; floods of the Seine damaged or destroyed them repeatedly, notably in 1196 and 1206. The Grand-Pont collapsed on 20 December 1296 and was replaced by two crossings: the Pont aux Meuniers downstream, a footbridge serving the mills, held by the chapter of Notre-Dame, and the Pont aux Changeurs upstream, held by the king (Brut 2017). The reference town has one bridge, if on a river, held by the lord or the town. Each crossing has its own holder, who keeps it and takes its toll, and its own traffic: a footbridge carries people and porters but not carts. A bridge is a street segment with a capacity and a toll, and its loss in a flood closes a route.

## Demography and health

All figures here are estimates. No population of this period has the parish registers needed for proper demographic measures, and the ruleset borrows from English manorial studies and from later French data where it must.

* Fertility: marital fertility consistent with a total fertility of 4.5 to 6 children for women who married and survived to 45. Women married in their late teens to early twenties, younger in the country than in town (estimate; Herlihy and Klapisch-Zuber 1985 give Tuscan figures, borrowed from Italy, of a median female age at first marriage around 18 in the fifteenth century).
* Mortality: life expectancy at birth of 25 to 35 years. About 25 to 30% of children died before their first birthday and 40 to 50% before 15. An adult of 20 could expect another 25 to 30 years (estimate; Russell 1958 for the order of magnitude).
* Towns were deadlier than the country, from crowding, fouled water and the arrival of the sick. The ruleset should give the town a mortality premium of 10 to 30% over its hinterland (estimate) and let migration, not births, sustain its size.
* Seasonal mortality: deaths peaked in late summer and autumn from dysentery and other gut diseases, especially in towns, with a second peak in late winter from respiratory disease and cold. Hunger raised mortality most in the months of the soudure before harvest.
* Epidemic disease before 1348: there was no plague in western Europe between the eighth century and 1347 (Biraben 1975). The killers were dysentery, typhoid, smallpox, measles, influenza, and ergotism (the "mal des ardents") from rye infected with ergot, which struck in wet years among people eating rye bread. Ergotism is a good fit for the simulation: its risk is a function of a wet harvest and the share of rye in the diet. Leprosy was endemic but slow and is better modelled as a status that sends a person to a leper house than as an epidemic.
* Famine: severe dearth recurred every decade or two; the worst in the period was around 1195 to 1197, and the Great Famine of 1315 to 1317 came just after it. In a famine year, mortality rose by perhaps 5 to 15% in the worst-hit places (estimate from English figures for 1315 to 1317, Campbell and Ó Gráda 2011, borrowed from England).
* Migration: towns grew in this period by migration from the countryside, mostly from nearby regions. Paris is the worked example: the toponymic surnames of the taille rolls show its migrants coming mainly from the Île-de-France, Normandy, Picardy and Champagne. The ruleset draws migrants from rural units in proportion to their population and inversely to distance, with more migration when the rural unit is short of land or food and the city's wages are above rural ones.

## Numbers for plausibility and generation

* Density: a market town held 100 to 200 people a hectare inside its wall (estimate), and a large city more. Paris is the worked example of a large city: within the wall of Philip Augustus it held about 200 people a hectare around 1200 (50,000 on about 253 ha); by 1300 the city had spilled into faubourgs and the density inside the wall was perhaps 300 to 500 a hectare, depending on which population is accepted (estimate from the figures above).
* Rural density: a parameter of each rural unit, from under 10 people per km² in uplands and thinly settled country to 40 to 60 in the densest countrysides around 1300 (estimate). The Paris basin was among the densest in Europe, at perhaps 40 to 60 (estimate; Fourquin 1964 for the high densities, from the 1328 hearth count).
* Holdings: a household of 3.5 adult equivalents needs about 900 kg of grain a year (at 260 kg each). Under three-field rotation, a hectare of winter corn gives about 700 kg net of seed, or about 640 kg after a tithe of one-twelfth; a hectare of spring corn about 500 kg net of seed, or about 460 kg after tithe. If the spring course goes wholly to the household's animals and to sale, the household needs about 1.4 ha of winter corn and 4.2 ha of arable in all, or about 4.7 ha if it also owes a champart of one-tenth. If it eats half its spring crop as barley bread, pulses and pottage, it needs about 3.1 ha, or 3.4 ha after storage losses (all estimates from the figures above). Many households around Paris held less and earned wages.
* Plots: in a large city, house frontages were narrow and plots deep; in Paris, the worked example, frontages were typically 4 to 8 m wide and 10 to 30 m deep, with a yard behind (estimate; Roux 2003 and the Atlas de Paris au Moyen Âge, Lorentz and Sandron 2006). In the reference town, plots were wider, 6 to 10 m, and deeper, with gardens.
* Streets: in a large city, as in Paris, streets were mostly 2 to 7 m wide; the main routes 7 to 10 m; alleys under 2 m (estimate from Lorentz and Sandron 2006). The reference town's market street is 8 to 15 m where it widens for the market.
* Buildings: houses in a large city, as in Paris, rose two to four storeys, timber-framed on a stone or plaster ground floor, gabled to the street, with cellars. Materials follow the region: timber framing in much of the north, brick in Flanders and the Low Countries, stone in the south and where it is cheap. In the reference town, one to two storeys was typical.
* Households per building: in a large city, as in Paris, one to four; in the reference town, one, with some rooms let (estimate).
* Occupations: the share of craftsmen in each of the Paris trades can be generated from the 1292 roll's proportions, and in the reference town from a list of the trades a market town needs per thousand people (estimate: per 1,000 people, about 2 to 3 bakers, 2 butchers, 1 to 2 smiths, 3 to 5 shoemakers, 2 to 4 taverns, 3 to 6 building craftsmen).

## What the mechanisms must express

These are the candidate mechanisms the sketch implies. Each has a one-line description, its parameters, and a judgement of whether it looks general (likely to be needed by Rome too) or specific to France. They are input to deriving the mechanism set, not decisions.

1. Calendar with movable feasts. Historical dates in the modern calendar: feasts and terms given in the period's own calendar and converted by its offset from the modern one, and Easter computed by the period's own computus and converted the same way, with movable feasts counted from it. Parameters: the period's calendar and its offset by date, the Easter rule, feast list (fixed or Easter-relative), which feasts and eves forbid or shorten work, which are fast days, term days. The calendar sets only when work is forbidden; it has no parameter for days worked, which are an outcome of hiring. General in form; the content is medieval Latin Christian.
2. Fast days and dietary substitution. On marked days, demand for some goods is replaced by demand for others. Parameters: kind of day, goods forbidden, substitutes and ratios. Specific to France in content, general in form if Rome has religious calendars that change consumption.
3. Money of account. Named units of account with fixed ratios between them, and an integer base unit in which all money is held. Parameters: units, ratios, base unit. General.
4. Share of harvest in kind, taken at the field. A levy of a fraction of a crop from a parcel or rural unit, taken before the crop is moved and credited at the field to the actor entitled to it, from where it moves only by carriage. It is a charge attached to a holding, not a tenure. Covers tithe and champart. Parameters: goods, fraction, order relative to other shares, recipient, collection point. General (Rome's tithes on provincial land, sharecropping).
5. Fixed money due on a parcel. A fixed sum per parcel per year, due at a term. Covers cens and ground rents. Parameters: amount, term, recipient, penalty for arrears. General.
6. Charge on a change of holder. A payment due when a holding changes hands, defined by its event (sale, inheritance by a direct or a collateral heir, or any succession), its base (the price, a customary fixed sum, or a year's revenue of the holding), its beneficiary and its exemptions, each set separately. Covers fees on sale (lods et ventes), relief and the quint. It is distinct from a toll on goods at a point. Parameters: event, base, rate or sum, beneficiary, exemptions. General in form (Rome's tax on inheritances has a different event and base).
7. Monopoly facility with fee in kind. A facility that households in a catchment must use, which takes a share of what it processes. Covers mill, oven and press. Parameters: facility kind, catchment (a lordship), fee fraction, who is bound. Specific to France at first.
8. Labour levy. Days of labour owed per household or member per period, to an actor's establishment or duty. Covers labour services (corvée), watch and ward, and castle guard. Parameters: days, season, who owes, commutation price. General (Rome's munera).
9. Status of person with incidents. A legal standing, separate from social class (27), that adds levies and restrictions: head tax, marriage fine, escheat of goods at death, exclusion from occupations, exemption from levies. A status may also make a person the property of a household, transferable by sale or bequest. Parameters: status list, per-status levies, exemptions, exclusions, manumission price, whether ownership is transferable. General (Rome's slavery and freedmen; slavery in Mediterranean cities of this period).
10. Apportioned lump-sum levy. A sum owed by a community to an actor, divided among its households by assessed wealth. Covers lump sums owed by towns to the prince, the taille abonnée and a town's own taille. Parameters: total, payer community, assessment base, exemptions. General.
11. Per-load toll at a point. A charge on goods passing a gate, bridge, river toll or entering a market, per vehicle or per load. Covers tonlieu, péage and market dues. Parameters: location, rate per carriage mode or per good, recipient. General (Rome's portoria).
12. Ad valorem tax on sales. A share of the value of goods sold at market or retail. Covers the maltôte and town excises and gabelles. Parameters: goods, rate, where collected. General.
13. Farm of a revenue. An actor sells the right to collect a revenue for a term to a bidder, who pays a fixed sum and keeps what he collects. Covers tithe farms, farms of excises and tolls, and the farms of a prince's local offices, such as the prévôtés. Parameters: revenue, term, auction rule, payment schedule. General (Rome's publicani).
14. Craft guild. A corporate actor tied to occupations, with entry fees, apprenticeship terms, limits on apprentices, rules on hours, fines and a watch duty. Parameters as listed under guilds. Specific to France; Rome's collegia may share some of it.
15. Rente. A perpetual charge on a property, created by a sale of capital, payable at terms and passing with the property. Parameters: capital, annual amount, terms, holder. Probably specific to France.
16. Lease and share tenancy. A term lease for money, a fixed rent in grain, or a share of the crop, with the owner's contribution of seed and stock. The champart is not this mechanism but a charge under 4. Parameters: term, rent or share, inputs supplied. General.
17. Market regulation. Rules on where and when goods may be sold, bans on forestalling, a regulated margin for bread. Parameters: goods, markets, hours, margin rule. Probably general.
18. Dearth response. Actions an actor takes when a price crosses a threshold: export ban, forced release, price ceiling, alms. Parameters: trigger, action, jurisdiction. General, with Rome's grain dole as a related but distinct mechanism.
19. Alms. A transfer of food or money from corporate actors to poor households, with a budget and a rule for who receives it. General.
20. Institutional household. A household of non-kin kept by a corporate actor, with places, an endowment and an admission rule. Covers religious houses, hospitals, leper houses, colleges, garrisons and a prince's court. General (already in the design).
21. Carriage monopoly. A corporate actor whose members must carry, or share in, goods on a route, such as a river city's privileged river merchants; the hanse of the marchands de l'eau at Paris is the worked example. Parameters: route, fee or share. Specific to this ruleset so far.
22. Jurisdictional patchwork. Several lords holding parcels in one city, each with its own rates, justice and receiver, or two lords holding the same parcels jointly in paréage and sharing their revenues. Parameters: lordship per parcel, and for a joint lordship the partners and their shares. General in form; large cities and bastides need it most.
23. Military levy. An obligation on a fief, a household or a community to provide armed men, and sometimes horses, carts or ships with their crews, for a term when summoned, or a money payment in place of them. Covers host service, the general summons, and the contingents of men and ships owed by towns, ports and abbeys. Parameters: who owes, number and kind of men or ships, term, who bears the cost, summons rule, commutation price, and the arms a household must keep by wealth. General in part: Rome's standing army is raised by enlistment, with compulsory levies as the exception.
24. Compulsory purchase. An actor buys a set quantity of a good from producers or merchants at a fixed price below the market's, delivered where it directs, and may pay late. Covers the prise, including when a court visits. Parameters: good, quantity, price as a share of the market price, delay of payment, place of delivery, trigger. General (Rome has the same mechanism).
25. Requisition. An actor takes lodging, food, fodder, carriage or draught animals from households or a community, in kind, free or at a fixed rate, up to a quota, or a commuted sum in place of it. Covers the gîte, including when a court visits. Parameters: what, by whom, rate, quota, commutation price. General (Rome has the same mechanism).
26. Common right. A right of a set of households to use land they do not hold, in a season, for a due: pasture, wood-gathering, pannage. Parameters: holders, land, season, limit on animals or wood, due. Probably general.
27. Social class. A ladder of classes, each defined by occupations and tenures or by their lack, with a precedence kept separate from income and wealth, grades, typical dependants, a ladder of wants, the dwellings it seeks as a kind of building and a share, and where it tends to live; and a rule by which a household's class is fixed and re-evaluated yearly. Parameters: classes and their precedence, defining occupations and tenures, grades, dependants, ladder of wants, dwelling shares, location, the rule (by birth, by occupation and tenure, or by wealth) and its thresholds, and which statuses place a household in a class whatever its wealth. General (Rome's orders and the plebs).
28. Itinerant household. An institutional household that moves between places on a schedule or at random, present in a town for a stay, during which its people and animals buy at the town's market and its keeper may trigger compulsory purchase (24) and requisition (25). Covers a prince's travelling court, and a bishop's or great lord's household on progress. Parameters: places visited, frequency, length of stay, number of people and animals, hosts owing requisition. General in form (a Roman governor or emperor on tour would use it).
29. Foundation. An actor, or partners in paréage, lays out streets and standard lots on land it holds and offers them to settlers on a set package of dues and customs, directly or through a locator. Covers villeneuves, villages of franchise founded new, bastides and the locators' foundations of the German east. Parameters: founder and partners with their shares, site, street plan, lot unit (house plot, garden, arable), cens and other dues per lot, the customs offered (as in 30), building deadline, the founder's outlay (clearing, church, mill, oven), and for a locator his holding, office and share of fines. General (Rome's colonies).
30. Grant of standing. A step that changes the levies, services, offices, justice and market rights of a settlement, granted by its lord or the prince, usually for a lump sum or a fixed yearly payment, and revocable by the grantor or a superior. Covers charters of franchise, market and fair grants, communes and consulates, and their suppression. A settlement's stage is the set of grants it holds. Parameters: grantor and any confirming superior, price and terms of payment, levies abolished, fixed or capped (taille, corvée, tolls, banalité rates), offices and court created, market and fair days with a protected radius against rival markets, the year-and-a-day rule, and what revokes it. It sets the terms of 10 for a taille abonnée and creates the town government of the corporate actors. General (Rome's grants of colonial or municipal status).
31. Change of plot. Households and actors alter parcels after founding: dividing a lot by inheritance or sale, building on its back, building out over a street or market place, and building outside the gates. Each change may owe a fee on sale (6), a fine or a licence fee. Parameters: rules of division at inheritance, minimum frontage, what the town or lord allows over the street and the fine or fee for it, and whether a suburb outside the wall is within the town's charter. General.

## Sources

- Balard, Michel. "Remarques sur les esclaves à Gênes dans la seconde moitié du XIIIe siècle." Mélanges de l'École française de Rome 80, no. 2 (1968): 627–680.
- Baldwin, John W. The Government of Philip Augustus: Foundations of French Royal Power in the Middle Ages. Berkeley: University of California Press, 1986.
- Baldwin, John W. Paris, 1200. Stanford: Stanford University Press, 2010.
- Bautier, Robert-Henri. "Les foires de Champagne: recherches sur une évolution historique." Recueils de la Société Jean Bodin 5 (1953).
- Beresford, Maurice. New Towns of the Middle Ages: Town Plantation in England, Wales, and Gascony. London: Lutterworth Press, 1967.
- Biraben, Jean-Noël. Les hommes et la peste en France et dans les pays européens et méditerranéens. 2 vols. Paris: Mouton, 1975–1976.
- Bonvalot, Édouard. Le Tiers État d'après la charte de Beaumont et ses filiales. 1884.
- Bove, Boris. Dominer la ville: prévôts des marchands et échevins parisiens de 1260 à 1350. Paris: CTHS, 2004.
- Bracton, Henry of. De legibus et consuetudinibus Angliae. Translated by Samuel E. Thorne as Bracton on the Laws and Customs of England. Harvard Law School Library, Bracton Online.
- Brut, Catherine. Review of Hélène Noizet, "Le pont parisien de Charles le Chauve." Bulletin monumental 175, no. 2 (2017): 174.
- Campbell, Bruce M. S. English Seigniorial Agriculture, 1250–1450. Cambridge: Cambridge University Press, 2000.
- Campbell, Bruce M. S., James A. Galloway, Derek Keene and Margaret Murphy. A Medieval Capital and its Grain Supply: Agrarian Production and Distribution in the London Region c. 1300. Historical Geography Research Series 30, 1993.
- Campbell, Bruce M. S., and Cormac Ó Gráda. "Harvest Shortfalls, Grain Prices, and Famines in Preindustrial England." Journal of Economic History 71, no. 4 (2011): 859–886.
- Cazelles, Raymond. Nouvelle histoire de Paris: de la fin du règne de Philippe Auguste à la mort de Charles V, 1223–1380. Paris: Hachette, 1972.
- Charter of the Forest, 1217. English translation in many collections, such as the Digithèque MJP of the Université de Perpignan.
- Claridge, Jordan, and John Langdon. "The Composition of Famuli Labour on English Demesnes, c. 1300." Agricultural History Review 63, no. 2 (2015): 187–220.
- Claridge, Jordan, and John Langdon. "Storage in Medieval England: The Evidence from Purveyance Accounts, 1295–1349." Economic History Review 64, no. 4 (2011).
- Customs of Lorris, 1155. English translation on Wikisource and in the Internet Medieval Sourcebook (Fordham University).
- Dollinger, Philippe. "Le chiffre de population de Paris au XIVe siècle: 210 000 ou 80 000 habitants?" Revue historique 216 (1956).
- Duby, Georges. Rural Economy and Country Life in the Medieval West. Translated by Cynthia Postan. London: Edward Arnold, 1968. (L'économie rurale et la vie des campagnes dans l'Occident médiéval, Paris: Aubier, 1962.)
- Dyer, Christopher. Standards of Living in the Later Middle Ages: Social Change in England c. 1200–1520. Cambridge: Cambridge University Press, 1989.
- Farmer, David L. "Prices and Wages." In The Agrarian History of England and Wales, vol. 2, 1042–1350, edited by H. E. Hallam, 716–817. Cambridge: Cambridge University Press, 1988.
- Farmer, Sharon. Surviving Poverty in Medieval Paris: Gender, Ideology, and the Daily Lives of the Poor. Ithaca: Cornell University Press, 2002.
- Fourquin, Guy. Les campagnes de la région parisienne à la fin du Moyen Âge, du milieu du XIIIe siècle au début du XVIe siècle. Paris: Presses universitaires de France, 1964.
- Friedmann, Adrien. Paris, ses rues, ses paroisses du Moyen Âge à la Révolution. Paris, 1959.
- Galloway, James A., Derek Keene and Margaret Murphy. "Fuelling the City: Production and Distribution of Firewood and Fuel in London's Region, 1290–1400." Economic History Review 49, no. 3 (1996): 447–472.
- Géraud, Hercule. Paris sous Philippe-le-Bel, d'après des documents originaux, et notamment d'après un manuscrit contenant le rôle de la taille imposée sur les habitants de Paris en 1292. Paris: Crapelet, 1837.
- Geremek, Bronisław. Le salariat dans l'artisanat parisien aux XIIIe–XVe siècles: étude sur le marché de la main-d'œuvre au Moyen Âge. Paris and The Hague: Mouton, 1968.
- Gies, Joseph, and Frances Gies. Life in a Medieval City. New York: Crowell, 1969.
- Gratian. Decretum, c. 1140. Edited by Emil Friedberg as Corpus iuris canonici, vol. 1. Leipzig: Tauchnitz, 1879.
- Green, Monica H. "Books as a Source of Medical Education for Women in the Middle Ages." Dynamis 20 (2000): 331–369.
- Gregory IX. Decretales (Liber extra), 1234. Edited by Emil Friedberg as Corpus iuris canonici, vol. 2. Leipzig: Tauchnitz, 1881.
- Guibert of Nogent. Monodiae (De vita sua), c. 1115. Book 3 is translated in part in the Internet Medieval Sourcebook (Fordham University).
- Herlihy, David, and Christiane Klapisch-Zuber. Tuscans and Their Families: A Study of the Florentine Catasto of 1427. New Haven: Yale University Press, 1985.
- Langdon, John. Horses, Oxen and Technological Innovation: The Use of Draught Animals in English Farming from 1066 to 1500. Cambridge: Cambridge University Press, 1986.
- Langdon, John, and Jordan Claridge. "Transport in Medieval England." History Compass 9, no. 11 (2011): 864–875.
- Lespinasse, René de, and François Bonnardot, eds. Les métiers et corporations de la ville de Paris: XIIIe siècle. Le livre des métiers d'Étienne Boileau. Paris: Imprimerie nationale, 1879.
- Lorentz, Philippe, and Dany Sandron. Atlas de Paris au Moyen Âge: espace urbain, habitat, société, religion, lieux de pouvoir. Paris: Parigramme, 2006.
- Lot, Ferdinand. "L'état des paroisses et des feux de 1328." Bibliothèque de l'École des chartes 90 (1929).
- Masschaele, James. "Transport Costs in Medieval England." Economic History Review 46, no. 2 (1993): 266–279.
- Mazzaoui, Maureen Fennell. The Italian Cotton Industry in the Later Middle Ages, 1100–1600. Cambridge: Cambridge University Press, 1981.
- Michaëlsson, Karl, ed. Le livre de la taille de Paris l'an de grace 1313. Göteborg, 1951.
- Michaëlsson, Karl, ed. Le livre de la taille de Paris l'an 1296. Göteborg, 1958.
- Michaëlsson, Karl, ed. Le livre de la taille de Paris l'an 1297. Göteborg, 1962.
- Millett, Fred B. Craft-Guilds of the Thirteenth Century in Paris. Bulletin of the Departments of History and Political and Economic Science 17. Kingston: Queen's University, 1915.
- Munro, John H. "Medieval Woollens: Textiles, Textile Technology and Industrial Organisation, c. 800–1500." In The Cambridge History of Western Textiles, edited by David Jenkins, vol. 1, 181–227. Cambridge: Cambridge University Press, 2003.
- Petit-Dutaillis, Charles. Les communes françaises: caractères et évolution des origines au XVIIIe siècle. Paris: Albin Michel, 1947.
- Picarda, Émile. Les marchands de l'eau: hanse parisienne et compagnie française. Paris, 1901.
- Prou, Maurice. Les coutumes de Lorris et leur propagation aux XIIe et XIIIe siècles. Paris, 1884.
- Roux, Simone. Paris au Moyen Âge. Paris: Hachette, 2003.
- Russell, Josiah Cox. Late Ancient and Medieval Population. Transactions of the American Philosophical Society 48, no. 3. Philadelphia, 1958.
- Slicher van Bath, B. H. The Agrarian History of Western Europe, A.D. 500–1850. London: Edward Arnold, 1963.
- Spufford, Peter. Handbook of Medieval Exchange. London: Royal Historical Society, 1986.
- Spufford, Peter. Money and its Use in Medieval Europe. Cambridge: Cambridge University Press, 1988.
- Strayer, Joseph R. The Reign of Philip the Fair. Princeton: Princeton University Press, 1980.
- Suger, abbot of Saint-Denis. De administratione (Liber de rebus in administratione sua gestis), c. 1144–1149. Latin text in the Bibliotheca Augustana.
