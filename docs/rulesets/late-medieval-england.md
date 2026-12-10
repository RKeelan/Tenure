# Late Medieval England: ruleset sketch

This is the untuned sketch of the Late Medieval England ruleset. It states, in the simulation's terms, what the ruleset has to express about food supply, labour, tenure, taxation, and how settlements were founded, grew and shrank, so that the mechanism set can be derived from it and from the other ruleset sketches together (see "Rulesets" in the [design](../Design.md)). Numbers are starting values with ranges and sources, not calibrated values. Where a figure is an estimate rather than a reported one, the text says so and says how it was made. Where English evidence of the period is missing and evidence from another country or another century is borrowed, the text says that too.

The ruleset describes the same region as the [High Medieval France sketch](high-medieval-france.md), a century and a half later and on the other side of the Black Death. Most of its institutions are later forms of the ones that sketch describes. Where the two share a mechanism this sketch names it and gives only what differs. The largest differences are in the numbers: fewer than half the people on the same land, so that wages are high, rents low and grain cheap relative to labour.

## Scope

### Period

The ruleset covers 1412 to 1464, and is calibrated on London and the south-east of England in the 1450s.

* The two dates are recoinages, so the period has one money. From 1412 to 1464 the silver penny and the gold noble kept the same weight and the same value in account (see Money).
* Wages were as stable as the coin. Building craftsmen in southern England were paid 6d a day and their labourers 4d from about 1412 until the 1530s (Phelps Brown and Hopkins 1955).
* The sources are dense. For London there are the accounts of London Bridge, which give weekly wages and prices from 1381 (Harding and Wright 1995), the Brewers' Company's book of 1418 to 1440, the returns of the alien subsidy from 1440 (Bolton 1998) and the accounts that English hosts kept of alien merchants' dealings in 1440 to 1444 (Bradley 2012). For the country there are the income tax of 1436 (Gray 1934), the wage statute of 1445, and the letters of the Paston family, which begin in the 1420s (N. Davis 1971–76).
* It begins after the two generations of upheaval that followed the Black Death of 1348–49, in which labour services and villeinage broke down and lords gave up farming their own demesnes. It ends before the recoinage of 1464–65, before printing reached England in 1476, and before population and prices began to rise again in the early sixteenth century.

The 1450s lie in the trough of what Hatcher (1996) calls the great slump of the mid fifteenth century: grain, wool and land were cheap, exports fell, and coin was scarce across Europe (Day 1978). They were also years of defeat and disorder. England lost Normandy in 1450 and Gascony in 1453, Kentish rebels under Jack Cade held London for several days in July 1450 (I. Harvey 1991), and civil war began in 1455. The ruleset's defaults describe a thinly peopled country: holdings large and some of them vacant, wages high, rents low, and towns with empty plots inside their bounds.

### Region and scales

The ruleset's scope is Latin Europe in the century after the Black Death, from the Mediterranean to the North Sea and the Baltic. Its goods, economy, tenures, levies and obligations are general systems with parameters, and regional forms are variants of them.

Its calibration region is London and the country that fed it: the Thames valley as far up as Henley and Oxford, Middlesex, Essex, Hertfordshire, Kent and Surrey, with East Anglia, and across the sea the English town of Calais and the fairs of Brabant, where most of England's wool and cloth were sold. The starting values come from there, and its institutions are the worked examples.

The kinds of place the ruleset covers, each with an example:

- a capital or great trading city of 40,000 to 100,000 or more: London, with Paris, Bruges, Ghent, Venice, Florence and Cologne elsewhere in the region;
- a provincial capital of 6,000 to 12,000, the seat of a bishop or the chief town of a region: York, Bristol, Norwich and Coventry;
- a market town of 1,500 to 3,000, the reference town below;
- a cloth township, a village or small town grown large on weaving and fulling without a town's government, such as Lavenham in Suffolk and Castle Combe in Wiltshire (Carus-Wilson 1959);
- a village of 10 to 40 households, many of them smaller than they had been in 1300 and some shrinking towards a single farm (Beresford 1954);
- a garrison and staple town: Calais, held by the English Crown, with a paid garrison and the compulsory market for English wool (see Customs and Military service).

Whether a town has a charter, a wall, a fair, a friary, an almshouse or a religious house is a fact about that town, set in its scenario, not a default of the ruleset. The ruleset is exercised at two scales.

* The reference town is one worked combination: a market town of 1,500 to 3,000 people under a lord or with a charter from the king, unwalled, with a weekly market, one or two annual fairs, a parish church, a religious guild that keeps a priest, an almshouse and perhaps a school or a bridge, several inns, and a court held by the lord's steward or by the town's own officers. Henley-on-Thames, where grain was loaded for London, and Stratford-upon-Avon, a bishop's borough whose Guild of the Holy Cross did much of the work of a town government, are examples of the type, but the reference town is generic and borrows no specific facts from them.
* The large city is London, at about 40,000 people in the 1450s with its suburbs, within a range of 35,000 to 50,000. Around 1300 it had held 80,000 or more; London, Southwark and Westminster together had about 40,000 to 45,000 in 1380, and the number did not grow until late in the fifteenth century (Barron 2004; Keene 1985a). No count survives between the poll tax of 1377, which found 23,314 lay people over the age of 14 in the City, and the subsidies of the 1520s, so the figure is an estimate. Westminster, the seat of the king's courts and offices, and Southwark, at the south end of London Bridge, were separate places under other lords, each of about two to three thousand people (Rosser 1989; Carlin 1996). The simulation treats the three as one city with several jurisdictions (see Corporate actors and their offices).

Each section below gives the general form first, with the reference town and London as worked examples, and marks what applies only to a large city.

### Calendar

The ruleset's dates are historical dates expressed in the modern (Gregorian) calendar, with the seven-day week, 24 equal hours a day, and the year beginning on 1 January. Simulated years are years of the period. Every feast and term falls where it fell in the period, converted from its Julian date by adding nine days, which is the difference between the two calendars from 1 March 1400 to 28 February 1500 (Julian). Michaelmas, 29 September in the Julian calendar, therefore falls on 8 October. Feasts keep their real place against the seasons, day length and farm work, which follow the sun at the town's latitude.

Easter is computed for each simulated year by the Julian computus and converted in the same way. Julian Easter falls between 22 March and 25 April, which is 31 March to 4 May in modern dates. The movable feasts and seasons are counted from it.

The liturgical year sets the holy days, the fast days and the payment terms. Each feast below has its Julian date and its modern date.

- Fixed feasts that matter: Christmas (25 December; 3 January of the next modern year), Epiphany (6 January; 15 January), Candlemas (2 February; 11 February), the Annunciation or Lady Day (25 March; 3 April), St John the Baptist or Midsummer (24 June; 3 July), Sts Peter and Paul (29 June; 8 July), Lammas (1 August; 10 August), the Assumption (15 August; 24 August), St Bartholomew (24 August; 2 September), Michaelmas (29 September; 8 October), All Saints (1 November; 10 November), Martinmas (11 November; 20 November), and the feasts of the parish's and the town's patron saints, which are parameters of the town.
- Movable feasts and seasons: Lent, from Ash Wednesday, 46 days before Easter; Easter; Hocktide, the Monday and Tuesday of the second week after Easter; the Rogation days, the Monday to Wednesday before Ascension; Ascension, 39 days after Easter; Pentecost or Whitsun, 49 days after; Trinity Sunday, 56 days after; Corpus Christi, 60 days after, the day of the great processions and plays of the towns; and the Ember days, as in the High Medieval France sketch.
- Payment terms: the English quarter days, Lady Day, Midsummer, Michaelmas and Christmas. Rents were paid at two or four of them, and Michaelmas ended the farming and accounting year. Servants were hired by the year at Michaelmas in the south and at Martinmas in the north.
- Days on which work is forbidden: Sundays and roughly 40 to 50 feasts, the number differing by diocese and by trade (B. Harvey 1972). That leaves about 265 to 275 days a year on which work is allowed. This is the calendar's rule; how many of those days anyone works is a result of the simulation (see Working hours). Work stopped early on Saturdays and on the eves of feasts.
- Fast and abstinence days: Fridays and often Wednesdays and Saturdays, Lent, Advent for the devout, Ember days and vigils. On these days demand moves from meat to fish, and in Lent away from eggs and dairy as well.

The agricultural year in lowland England, in Julian dates with modern dates nine days later:

- Winter corn (wheat and rye) sown from late September to November.
- Spring corn (barley, oats, peas and beans) sown from February to April.
- Sheep washed and shorn in June; hay in late June and July.
- Grain harvest from about Lammas to mid September, with threshing through the autumn and winter.
- Stubble and common meadows opened to the village's animals after harvest, and on lammas lands from Lammas to Candlemas.
- Cattle and pigs that will not be wintered slaughtered around Martinmas.
- The hunger gap from late spring until the new harvest, when grain prices peak.

The Mediterranean variant is the one the High Medieval France sketch gives.

The trading year:

- A town may hold one or more weekly market days and annual fairs; both are facts of the town. The reference town has one market day and one or two fairs. London has markets every day, and St Bartholomew's fair at Smithfield in late August, for cloth.
- The four fairs of Brabant set the year for England's cloth trade: at Bergen-op-Zoom the Easter fair and the Cold fair in late autumn, and at Antwerp the Whitsun fair and the St Bavo fair in October. English merchants shipped cloth to each, and debts for wool sold at Calais were commonly made payable at them (Hanham 1985).
- Sea trade is seasonal. The wine fleet from Gascony reached England in late autumn with the new vintage and again in spring. The herring fair at Great Yarmouth ran from Michaelmas to Martinmas. The towns of the German Hanse forbade their ships to sail between Martinmas and 22 February (Dollinger 1970). The galleys of Venice and the carracks of Genoa came once a year. In the simulation these matter as gateways whose capacity and prices change with the season.
- The king's courts at Westminster sat in four terms, Michaelmas, Hilary, Easter and Trinity, which together filled about a third of the year. In term the suitors, lawyers and their servants swelled the demand of Westminster and of London's inns and cookshops (Rosser 1989).

Reading sources:

- Sources are dated in the Julian calendar. To convert a Julian date to the modern calendar, add nine days. Dates of historical events in this sketch are given as the sources give them, in the Julian calendar.
- The English year began on Lady Day, 25 March, so a date between 1 January and 24 March in a source belongs to the following modern year.
- Official documents are dated by the regnal year, as in "the 23rd year of Henry VI", which ran from 1 September 1444 to 31 August 1445. Statutes are cited that way: 23 Hen. VI c. 12 is the twelfth chapter of the statute of that year. Accounts usually run from Michaelmas to Michaelmas.
- Sources often date by feast, as in "the Monday after Michaelmas", which needs the feast's weekday in that year.
- Clocks that struck equal hours stood in most large towns by this period, and sources give times by the clock as well as by the canonical hours.

### Money

England had one money of account, the pound sterling of 20 shillings, each of 12 pence, so 240 pence to the pound. Sums were also reckoned in the mark, two-thirds of a pound (13s 4d, or 160 pence), which was never a coin. The abbreviations are £, s and d.

The ruleset's money of account is the pound sterling in the coinage of 1412 to 1464. Every price, wage, rent and levy in the ruleset is in that money. The simulation holds all money as a whole number of the ruleset's base unit, one hundredth of a penny: a penny is 100 units, a shilling 1,200, a mark 16,000 and a pound 24,000. Prices are held finer than the base unit, in fixed point. The simulation does not model coins.

The coins in use, for reading sources, were the silver penny, halfpenny and farthing (a quarter of a penny), the groat of 4d and the half-groat, and in gold the noble of 6s 8d, with its half and quarter. From 1412 the penny weighed 15 grains of silver (about 0.97 g) and the noble 108 grains of gold. In 1464–65 Edward IV cut the penny to 12 grains, raised the noble to 8s 4d, and struck two new gold coins, the ryal at 10s and the angel at 6s 8d, which is where the period ends.

Coin was scarce throughout the period, most of all in the 1440s and 1450s, when the mints of north-western Europe struck little or nothing for years at a time (Day 1978; Spufford 1988). Sales on credit, payment in goods, and debts set off against each other filled the gap. Since the simulation holds money of account and not coin, the scarcity appears in the ruleset only as the terms of credit on which goods are sold (see What the mechanisms must express).

Rates for comparison with other evidence of the period (Spufford 1986): the Venetian ducat was worth about 41 to 47 pence sterling between 1444 and 1463; and the pound groot of Flanders, the money of Bruges and of the Brabant fairs, stood a little below the pound sterling, at about 22 Flemish shillings to the pound sterling in 1438. The livre tournois of France had been debased during the war and was worth far less against sterling than the livre of the High Medieval France sketch, so the two rulesets' prices cannot be compared through the livre.

### Units of measure

English measures were set by statute and kept as standards at the Exchequer and in the towns, but local measures still differed, and some goods were sold heaped and others level. The ruleset stores and states every quantity in SI units, and uses the values below to convert figures from sources. They are the later statutory values where the fifteenth-century ones are not known to differ.

- Grain: 1 quarter = 8 bushels; 1 bushel = 4 pecks = 8 gallons. The Winchester bushel is about 35.2 litres, so a quarter is about 282 litres. A quarter of wheat weighs roughly 215 kg at 0.75 to 0.78 kg per litre, a quarter of barley about 175 kg, of oats about 125 kg and of malt about 150 kg (estimates from modern bulk densities).
- Wine: 1 tun = 2 pipes = 4 hogsheads = 252 gallons. The wine gallon is about 3.79 litres, so a tun is about 954 litres. A ship's size was given in the tuns of wine it could carry.
- Ale and beer: the ale gallon is about 4.62 litres. The barrel was 32 gallons for ale and 36 for beer.
- Weight: the avoirdupois pound of 16 ounces, about 453.6 g; the stone of 14 lb for wool; the hundredweight of 112 lb, about 50.8 kg. Wool was sold by the sack of 364 lb, about 165 kg, and the customs counted 240 woolfells as a sack. Lead was sold by the fother, about 19½ hundredweight or roughly 990 kg.
- Cloth: the yard, 0.9144 m, and for linen the ell of 45 inches, about 1.14 m. The standard woollen broadcloth, the cloth of assize, was 24 yards long and 1¾ to 2 yards wide when finished, about 22 m by 1.6 to 1.8 m or roughly 37 m², and it is the unit of the customs accounts.
- Length: the foot, 0.3048 m; the statute perch of 16½ feet, about 5.03 m, with local perches of 18 to 24 feet. Miles in sources are customary and vary.
- Area: the statute acre of 160 square perches, about 0.405 ha. A yardland or virgate, the standard peasant holding, was commonly 30 acres, about 12 ha, but ran from 15 to 40 acres from one manor to another.

The ruleset's units for each good are given in the next section.

## Goods

The simulation tracks a good only if a household, an establishment or a levy treats it differently from the goods around it. The goods serve a town anywhere in Latin Europe in the period. Where a good matters only in some regions, its entry says which; a town elsewhere has little or none of it, or imports it through the outside world. Each good has the unit the ruleset stores it in and, where sources measured it differently, the measure to convert from. The list is the High Medieval France sketch's with seven goods added (malt, beer, hops, paper, tin as a good of its own, pewter ware and gunpowder), and the entries say where a good's trade or use had changed since 1300.

Grain and bread:

- wheat (kg; sources measure it by the quarter, about 215 kg, and the bushel, about 27 kg), by this period the bread grain of most English households, labourers included (Dyer 1989);
- rye and maslin, as one good (kg), the bread grain of poorer soils, of the Baltic, and of dearth years, when it was shipped west from Prussia;
- barley (kg), most of it malted for ale and beer, with dredge, a mixture of barley and oats, counted as barley;
- oats (kg), for horses and for pottage, and a food grain in the uplands;
- millet (kg), regional to south-western France and northern Italy;
- malt (kg; by the quarter, about 150 kg), barley or dredge steeped, sprouted and dried by a maltster. It is a good of its own because it was made in the country and carried to the towns as malt: more malt than wheat came down the Thames and the Lea to London (Campbell et al. 1993);
- wheat flour and rye flour, as two goods (kg);
- wheat bread and rye bread, as two goods (kg). English towns sold bread in loaves of a farthing, a halfpenny and a penny whose weight followed the price of grain under the assize of bread, so the ruleset stores bread by weight and lets the loaf be a presentation.

Brown and barley bread are stylised as rye bread. Horse-bread, baked from peas, beans and bran for travellers' horses and sold by bakers and innkeepers, is not tracked; the pulses and oats it was made of are.

Other food:

- pulses, peas and beans (kg), for pottage, for fodder and for fattening pigs;
- garden produce, vegetables and fruit, as one good (kg);
- chestnuts (kg), regional to the uplands of southern France and Italy;
- meat, fresh beef, mutton and pork, as one good (kg), forbidden on fast days, and eaten in far greater quantity than in 1300 (see Consumption per head);
- salt pork and bacon, with lard, as one good (kg);
- fresh fish (kg), from rivers, ponds and the coast;
- preserved fish (kg), salted herring in barrels, smoked red herring, and stockfish, the dried cod of Norway and Iceland, to which ships of Bristol, Hull and Lynn sailed in this period;
- cheese (kg), forbidden in Lent;
- milk, butter and eggs, as one good (kg), forbidden in Lent;
- olive oil (litre), the cooking fat of the south, and in the north an import from Spain and Italy for Lent, for lamps, for soap and for oiling wool before it was spun;
- nut and seed oils, as one good (litre);
- honey (kg);
- salt (kg), much of it by this period the cheap sea salt of the Bay of Bourgneuf on the French Atlantic coast, carried north each year in fleets by Hanseatic and Dutch ships (Bridbury 1955), beside the salt of Cheshire's brine springs, Lüneburg and the Mediterranean pans. France taxed it through a royal monopoly, the gabelle (see The Crown's revenues).

Drink:

- wine (litre; by the tun, about 954 litres, and the gallon), the main drink wherever vines grew. In England it was an import and a drink of gentry, clergy and taverns: red wine from Gascony, which England held until 1453, Rhenish wine through Cologne, and the sweet wines of Greece and Spain brought by Italian ships (James 1971);
- ale (litre; by the ale gallon, about 4.62 litres), brewed from malt, water and yeast, the daily drink of England. It kept only a week or two, so it was brewed and sold in every street and village;
- beer (litre), brewed with hops, which kept for months, travelled, and cost less to make because the same malt gave more drink. It was the drink of northern Germany and the Low Countries, and in England in this period was brewed in London and the east-coast ports, mostly by immigrants from the Low Countries, and supplied to ships and garrisons (Bennett 1996; Unger 2004). It is a good apart from ale because it differs in its inputs, its keeping and its makers;
- hops (kg), grown in the Low Countries and northern Germany and imported to England.

Cider and perry are not tracked.

Fuel and light:

- firewood (kg), sold in London as faggots and as billets of regulated sizes;
- charcoal (kg; by the quarter);
- peat (kg), the fuel of Holland, Flanders and the English fens;
- sea coal (kg; by the chaldron, a measure whose size in this period is uncertain), shipped down the coast from Newcastle to London and the east-coast towns and across to the Low Countries, burned by smiths, lime-burners and brewers and by some households (Galloway, Keene and Murphy 1996);
- tallow candles (kg);
- wax, beeswax and the candles made from it, as one good (kg), much of it imported from the Baltic by the Hanse, and burned in quantity before altars and at funerals.

Water:

- water (litre), as in the High Medieval France sketch: a well, conduit or stretch of river has a capacity, a flow in cubic metres a day, and households draw from it up to that capacity; a cistern is the one store.

Building materials:

- building stone (m³);
- lime (kg);
- plaster (kg), where gypsum is found; elsewhere lime and clay take its place;
- timber (m³), oak for framing and ships, and boards of Baltic oak and fir imported by the Hanse;
- brick (piece; by the thousand), the walling of Flanders, the Low Countries, the Baltic coast and Lombardy, and in this period of eastern England too, where castles, colleges and chimneys were built of it from the 1430s (Smith 1985);
- roof tiles and slates, as one good (piece; by the thousand). London had required tile or other fireproof roofing since the thirteenth century;
- thatch and straw, as one good (kg), the roofing of the country and of small towns;
- sand (kg);
- lead (kg; by the fother), mined in Derbyshire, the Mendips and the northern Pennines, for roofs, gutters, pipes and window cames, and the material of water conduits;
- glass (kg), window glass imported from Normandy, the Rhineland and the Low Countries or made in the forests, and by this period set in the windows of merchants' and gentlemen's houses as well as churches.

Cloth and clothing:

- wool (kg; by the sack of about 165 kg), England's chief raw export, graded by the district it came from, and sold abroad through the Staple at Calais (see Customs);
- yarn (kg), spun mostly by women at home, in the country as much as in town, and put out to them by clothiers;
- unfinished cloth (m²), woven but not yet fulled, dyed or finished. Much English cloth was exported white, to be dyed and finished in the Low Countries;
- coarse woollen cloth (m²), with the narrow and cheap cloths, kerseys, straits, friezes and russets;
- fine woollen cloth (m²; by the cloth of assize, about 37 m²), the broadcloth of the West Country, Suffolk and Essex and of Flanders, Brabant, Normandy and Italy. In this period England exported more wool as cloth than as fleece (Carus-Wilson and Coleman 1963);
- dyestuffs, as one good (kg): woad from Languedoc and Lombardy, madder from Zeeland, and kermes, called grain, for the costliest reds;
- alum (kg), the mordant that fixes dyes, mined in Asia Minor and shipped by the Genoese until the Ottomans took their works at Phocaea in 1455, and after its discovery at Tolfa in the Papal States in 1461 mined there as a papal monopoly;
- flax and hemp, as one good (kg);
- linen cloth (m²), most of what England used imported from the Low Countries, northern France and Germany, and the staple of London's mercers (Sutton 2005);
- cotton (kg), imported from the Levant through Venice and Genoa;
- fustian (m²), of linen warp and cotton weft, made in Lombardy and by this period in the towns of southern Germany;
- furs (pelt), in this period mostly lamb and rabbit, as the squirrel skins of the Baltic gave way to cheaper pelts and to marten and sable for the rich (Veale 1966);
- clothing (piece);
- shoes (pair).

Animal products:

- hides and leather, as two goods (hide);
- tallow (kg);
- soap (kg), soft soap from tallow or oil and ash, and the hard white soap of Castile.

Writing materials:

- parchment (skin), for charters, court rolls, deeds and the better books;
- paper (ream of about 500 sheets), made in Italy, France and Germany and imported to England, which had no paper mill. By this period it was the usual material for letters, accounts and registers, at a fraction of the price of parchment.

Metals:

- iron ore (kg);
- iron (kg), bar iron and steel, including the iron of northern Spain and of Sweden, imported in quantity;
- tools and ironware (kg);
- nails (kg; by the thousand);
- tin (kg), mined in Cornwall and Devon and nowhere else in the region in quantity, taxed at the smelting house (see The Crown's revenues), and exported across Europe as metal and as pewter (Hatcher 1973);
- copper and its alloys, brass, latten and bronze, as one good (kg), with the pots, pans and basins made of them, many imported from the Meuse valley and Cologne;
- pewter ware (kg), plates, dishes and pots of tin alloyed with a little lead or copper, made above all in London, and in this period bought by yeomen and craftsmen as well as the rich (Hatcher 1973; Dyer 1989);
- arms and armour (kg), including the longbows and arrows that English law required men to keep, whose yew staves were imported, and guns;
- gunpowder (kg), with the saltpetre and sulphur it is made from, bought by princes, garrisons and towns for their guns.

Wares and vessels:

- pottery (kg);
- barrels (piece);
- rope (kg);
- pitch and tar (kg), from the Baltic;
- vessels, boats and ships, held as carrying capacity (tonne of burden).

Fodder:

- hay (kg).

Livestock:

- horses and mules, as one good (head). In England horses had replaced oxen for carting and for much ploughing (Langdon 1986);
- cattle (head);
- sheep and goats, as one good (head), sheep being the main use of the land that had gone out of tillage;
- pigs (head);
- poultry, as one good (head).

Costly goods:

- spices and sugar, as one good (kg), the trade of London's grocers;
- silk (kg), raw silk and thread, worked in London by silkwomen into ribbons, laces and girdles;
- silk cloth (m²), the damasks, satins and velvets of Lucca, Venice, Genoa and Florence;
- precious metal (kg), silver and gold as bullion;
- plate and jewellery (kg);
- books (piece), in this period written by hand by scribes working for stationers, on parchment or paper. Printing with movable type began at Mainz about 1455 and reached England in 1476; a scenario set late in the period on the continent could add the press as a recipe that makes books from paper.

That is 90 goods, inside the design's ceiling of 100.

## Food supply

### Land, rotation and pasture

England had more land than its people could till. Between 1300 and 1450 the arable shrank and pasture grew: lords and tenants put their worst ploughland down to grass, kept more sheep and cattle to the acre of corn, and let some villages dwindle to a farm and its flocks (Campbell 2000; Dyer 2005). So the ruleset gives each rural unit its arable, meadow, pasture and wood as separate quantities, and a rural unit's harvest is limited by the labour it has and the price it can get, not by its land, the reverse of the High Medieval France sketch. What a unit does not till it grazes.

Field systems differed by region, and the ruleset gives each rural unit a rotation and the fraction of its arable in each course.

* In the Midlands, the open fields of a village lay in two or three great fields under a common rotation of winter corn, spring corn and fallow, with the fallow and the stubble grazed in common.
* In Kent, Essex, East Anglia and the west, holdings were more often enclosed or in small irregular fields, with rotations each farmer chose. Norfolk sowed more barley than wheat and folded its sheep on the arable.
* Elsewhere in the region the rotations are those of the High Medieval France sketch: three-course in the northern plains, two-course in the Mediterranean.

### Seed and yields

English demesne accounts are the best series of medieval yields in Europe, but they thin out after 1400, as lords leased their demesnes and stopped recording harvests (Campbell 2000). What survives shows yields in the early fifteenth century no higher than in 1300.

* Yields net of seed in 1450–59, from Campbell's database of manorial accounts as tabulated by Broadberry et al. (2015): wheat about 6.1 bushels an acre, barley 6.6 and oats 6.5, before tithe. In 1400–09 they were 6.3, 8.0 and 6.6. In the ruleset's units that is about 400 kg a hectare for wheat, 355 kg for barley and 250 kg for oats, which are the starting values.
* Seed: wheat at about 2½ bushels an acre, about 170 kg a hectare, and barley and oats at about 4 bushels, about 215 kg and 155 kg a hectare (estimate from Campbell 2000).
* Together these give a gross yield of about 570 kg a hectare for wheat and for barley, and yield ratios of about 3.4 to 1 for wheat and 2.7 to 1 for barley and oats, with a range of 3 to 6 for wheat on good land.

Sheep: a fleece weighed about 1.2 to 1.5 lb, about 0.55 to 0.7 kg, lighter than in 1300 (Stephenson 1988). A sack of wool was the clip of about 250 to 300 sheep.

### Year-to-year variation

The starting values are those of the High Medieval France sketch, which were taken from English series that run through this period: a coefficient of variation of 0.2 to 0.25 for the yield ratio, strongly correlated across the hinterland, with a small autocorrelation (Campbell 2000; Campbell and Ó Gráda 2011).

The worst run of the period was 1437 to 1440: wet summers and failed harvests across north-western Europe, wheat at two to three times its usual price in England, and deaths from hunger and from the epidemic that followed. It is the test case for the ruleset's dearth mechanisms (see Intervention in dearth). After it, harvests were ample and prices low for a generation.

### Storage and loss

As in the High Medieval France sketch: 5% a year in good granaries and 10 to 15% in poor storage, grain kept in the sheaf until it is threshed for sale, flour keeping weeks and bread days (estimates). Ale spoils faster than anything else the ruleset stores: the sketch starts it at a loss of half its stock after ten days, and beer at 5% a month (estimates from the keeping times in Bennett 1996 and Unger 2004).

### Carriage

The modes, loads and speeds are those of the High Medieval France sketch, with these differences.

* Cost by road. Masschaele (1993) found road carriage of grain at about 1 to 1.5 pence a ton-mile around 1300, and costs by land, river and sea in the ratio 8 to 4 to 1. Carters' wages had since more than doubled while grain had not, so carriage took a larger share of the value of what it carried. The sketch starts road carriage at 1.5 pence a tonne-kilometre, about 2.5 pence a ton-mile (estimate, scaling Masschaele's rate by the rise in wages; no fifteenth-century series was found for this sketch), river carriage at half of that and sea carriage at one-eighth.
* At that rate, carting a tonne of wheat 10 km costs 15 pence, 5% of its value at 0.3 penny a kilogram, and 50 km costs 25%. Cheap grain does not travel far by road.
* Carts in England were two-wheeled and drawn by horses, which had replaced oxen on the road (Langdon 1986).
* Livestock walk to market. Cattle were driven from Wales and the north to the pastures of the Midlands and the home counties to be fattened, and on to London's market at Smithfield, at 15 to 25 km a day, losing weight as they went (estimate). The ruleset expresses droving as carriage in which the good carries itself, with a drover's wage, a loss of weight for each day on the road, and pasture needed along the way.
* The sea is nearer than in the Paris basin. Most English towns of any size stood on the coast or a tidal river, and coal, grain, salt, fish and wine moved along the coast.

A large city on a tidal river, with London as the worked example:

* Around 1300, when it was twice the size, London drew its grain from about ten counties, by cart from within about 30 km and by water from much further (Campbell et al. 1993). Grain came down the Thames from Henley, about 55 km away by road and about 105 km by the river, which was the highest point barges could easily reach. It came up the estuary from Faversham and the other small ports of north Kent, and from Essex. Malt came down the River Lea from Ware and Hertfordshire. By the fifteenth century the smaller city drew its wheat from a smaller region and its malt from a wider one, because its people drank more ale a head (Galloway 1995).
* Firewood and charcoal came by cart from the woods of Middlesex, Surrey and Kent within about 20 km and by river from the Chilterns above Henley (Galloway, Keene and Murphy 1996). Sea coal came from Newcastle, about 500 km by sea.
* London Bridge divided the port. Seagoing ships unloaded below it, at Billingsgate and the quays down to the Tower. River boats from upstream unloaded above it, at Queenhithe. The bridge had a drawbridge through which a ship could pass upstream for a toll.
* Overseas trade was by English ships and by foreign ones. The Hanse's ships brought Baltic goods to their own quay, the Steelyard. Venice sent state galleys to London with spices and silks, and Genoa sent carracks, the largest ships of the age, to Southampton, from where their cargoes came to London by road and coaster (Ruddock 1951).

### Markets and trading privileges

* A market town has a market place where grain, bread, meat, fish and ale are sold on market day under the rules of the lord or the town. Buying before the market opened or on the way to it (forestalling), buying to sell again in the same market (regrating) and buying up a crop to hold for a rise (engrossing) were offences everywhere. The ruleset expresses this as it does in the High Medieval France sketch: grain sold in the town passes through a market, and households buy at their assigned market.
* The assize of bread and ale, a national rule that each town's officers applied, tied the weight of the farthing loaf and the price of a gallon of ale to the current price of grain, and fined bakers and brewers who broke it (J. Davis 2012). The fines on brewers were so regular that they worked as a licence fee. The ruleset gives bakers and brewers a fixed allowance for each kilogram of grain or malt they use, so that the prices of bread and ale follow grain.
* A large city has several markets, specialised by good, and landing places where goods arrive. London is the worked example: grain was sold from the boats at Billingsgate and Queenhithe and from carts at Newgate and Gracechurch; meat at the shambles by Newgate, at Eastcheap and at the Stocks; fish at the Stocks and in Bridge Street; livestock and horses at Smithfield, outside the wall; and general goods along Cheapside, the widest street. Leadenhall, rebuilt in the 1440s, was a market for country sellers of poultry, meal and other goods, with a granary above (see Intervention in dearth).
* A town's freemen had a monopoly of its retail trade. In London only a citizen could keep a shop or buy to sell again; an Englishman who was not a citizen, called a foreign, and an alien merchant could each sell only wholesale and only to citizens, not to one another. A rule could also name the one place where outsiders might sell a good: country clothiers had to sell their cloth at Blackwell Hall, which the City bought for the purpose in 1396.
* Alien merchants were watched as well. A statute of 1439–40 required each to lodge with an English host, who recorded what he sold and bought, and to spend what he took on English goods within a set time; the hosts' returns for 1440 to 1444 survive (Bradley 2012).
* The export of English wool was a monopoly of the Company of the Staple, whose members alone could ship it, and only to Calais, apart from wool that Italian merchants shipped direct to Italy under royal licence (Lloyd 1977). The export of cloth to the Low Countries was in the hands of a looser fellowship, the Merchant Adventurers, in which London's mercers led (Sutton 2005). The merchants of the Hanse, by old royal charters, paid lower customs than the English themselves (Lloyd 1991).

The ruleset expresses these privileges as rules on who may sell what, to whom and where: a status that carries the right to retail, a market that outsiders must use for a good, and a body whose members alone may take a good through a gateway.

### Stockholders

* Households hold their own grain where they grow it. Urban households of this period bought bread and ale more than they baked and brewed.
* Farmers hold most of the country's grain. Lords had leased their demesnes, so the great seigneurial granaries of 1300 were gone; the lessee, a yeoman or a gentleman's bailiff, threshed and sold through the year (Du Boulay 1965).
* Tithe-owners, rectors, monasteries and the laymen who farmed their tithes, still received a tenth of the crop in kind, and were the main stockholders that did not grow what they held.
* Merchants, cornmongers, bakers, brewers and maltsters buy from farmers and hold stock in town. Henley's merchants kept granaries there for the London trade.
* A town may hold a public stock. London built a granary for one after the dearth of 1438–40 (see Intervention in dearth).

The design's stock release rule applies to all of them.

### Consumption per head

The ruleset gives consumption by age and sex as fractions of an adult male equivalent. The values differ from the High Medieval France sketch's because people who could afford more ale, meat and fish ate less bread. At Sedgeford in Norfolk the bread given to harvest workers fell from 41% of the value of their food in 1256 to 15% in 1424, while meat rose from 4% to 28% and ale from 13% to 41% (Dyer 1988).

- Bread grain: 200 to 250 kg of wheat per adult-male equivalent per year, about 0.55 to 0.7 kg a day, starting at 225 kg (estimate, the French figure reduced for the calories that ale and meat supply). Averaged over all ages, about 165 to 205 kg a head.
- Ale: 1 litre a day per adult-male equivalent in an ordinary household, with a range of 0.5 to 2 (estimate). Sedgeford's harvest workers had over six pints a day each in 1424, about 3.6 litres (Dyer 1988), and servants in great households were commonly allowed a gallon, about 4.6 litres (Woolgar 1999). A quarter of malt made about 60 gallons of ordinary ale, with a range of 50 to 90 according to strength, so a litre of ale takes about 0.55 kg of malt (estimate from Bennett 1996). A litre a day is therefore about 200 kg of malt a year, nearly as much grain as the bread. Beer took less malt for the same drink, perhaps half as much (estimate from Unger 2004).
- Wine: in England little outside gentry and clerical households and taverns; in the wine regions as in the High Medieval France sketch.
- Meat: 30 to 50 kg a head a year in a town, and more in gentry households (estimate from Dyer 1989).
- Fish: 10 to 20 kg a head a year, most of it on fast days (estimate).
- Firewood: 1 to 2 t per household per year, or its equivalent in coal, charcoal or peat (estimate).
- Salt: 5 to 8 kg a head a year (estimate).
- Water: 10 to 20 litres a head a day, and more for brewing, dyeing and tanning (estimate).

Bread and ale together come to about 1.5 to 2 quarters of grain a head a year, which agrees with the 1.65 quarters that Campbell et al. (1993) allow a Londoner for bread, ale and horse fodder together around 1300.

A household of four, about 3.5 adult-male equivalents, needs about 790 kg of bread grain a year and, for two and a half adult-equivalents of ale drinkers at a litre a day, about 910 litres of ale. For this check, assume a fully employed country labourer who earns 4 pence a day without food for 250 days, 1,000 pence or £4 3s 4d a year. That is an assumption about one household, not what the simulation pays.

- Bought as grain at 0.3 penny a kilogram, the bread grain costs about 240 pence, 24% of the wage.
- Bought as bread, with a miller's toll of one-sixteenth and a baker's allowance of about 12 pence a quarter, it costs about 300 pence, 30% of the wage (estimate).
- The ale, about 200 gallons at 1 to 1½ pence a gallon, costs 200 to 300 pence, 20 to 30% of the wage.

Bread and ale together take about half the wage, against the 62 to 96% that bread alone takes in the High Medieval France sketch. The rest goes on meat, fish, fuel, rent and clothing. So a doubling of the grain price does not starve this household: it drinks less ale or weaker, eats less meat, and buys cheaper bread. The dearth experiments should show that order of retreat, and hunger only for households with no steady earner or in a run of bad years. A household's ladder of wants has to say which goods it gives up first.

Prices, as starting values:

- wheat at 0.3 penny a kilogram, a little over 5s a quarter. The national average was about 4s 6d a quarter in the 1440s and 5s 1d in the 1450s and 1460s, and it reached 10s 10d in 1439 (Clark 2004; Farmer 1991 has the fuller series), with local prices in that dearth up to three times the usual;
- barley about 3s a quarter, 0.2 penny a kilogram; malt about 4s a quarter, 0.3 penny a kilogram; oats about 2s a quarter, 0.2 penny a kilogram (estimates, to be set from Farmer 1991);
- ale 1 to 2 pence an ale gallon according to strength, 0.2 to 0.4 penny a litre, and beer somewhat less (estimate);
- beef and mutton about ¼ to ½ penny a pound, 0.5 to 1.1 pence a kilogram.

London's prices were above those of the country that fed it by the cost of carriage.

### Intervention in dearth

* The Crown regulated the trade in grain by price. A statute of 1437, made permanent in 1445, let anyone export grain without a licence while wheat was at or below 6s 8d a quarter and barley 3s; above those prices export needed a licence. A statute of 1463 forbade imports while prices were below the same levels. The ruleset expresses both as a gateway that opens or closes to a good when its price crosses a threshold.
* Towns enforced the assize and the rules against forestalling more strictly in dearth, searched for hoarded grain, and bought grain themselves. London is the worked example. In the dearth of 1438–39 the mayor, Stephen Brown, had rye shipped from Prussia and sold in the City (Stow 1603). In the following years a later mayor, Simon Eyre, rebuilt Leadenhall at his own cost as a market with a granary above it, for the City to store grain against the next dearth (Stow 1603; Barron 2004).
* A public granary is thus a mechanism of this ruleset, where it was the exception in the High Medieval France sketch. Its parameters are the capacity, who pays for the stock, the price at which it buys and the price at which it releases. The Imperial Rome sketch has the same mechanism under public stockholding.
* Alms in dearth came from religious houses, fraternities, parishes and the wills of the rich, as in the High Medieval France sketch.

## Labour

### Statuses of person

A status is legal standing, separate from class. The statuses are those of the High Medieval France sketch, with these differences in the period.

* Free. By this period the standing of nearly everyone in England.
* Unfree (villein, bondman or neif). The status survived in law, and some lords still listed their bondmen by blood, took chevage from those who had left the manor and sold them their freedom, but as a way of getting labour it was dead. Customary land was held for money rent by free and unfree alike, and most tenants were free in all but the name of their tenure (Bailey 2014). The ruleset's default for England is a share of unfree households of a few per cent, with no labour services. Elsewhere in the region the share is a parameter: serfdom was heavier than it had been in parts of Catalonia, where the remença peasants fought a war against their lords from 1462 and won their freedom in 1486, and it persisted in Burgundy and much of Germany.
* Noble. In England nobility in the strict sense was the peerage, about fifty to sixty lay lords summoned to parliament. Below them the gentry, knights, esquires and gentlemen, were a rank and not a legal status: they paid the same taxes as anyone and were tried in the same courts. In France and Castile, by contrast, nobility exempted a man from the main direct tax. So whether noble status exempts a household from a levy is a parameter, off in England and on in France.
* Cleric. Subject to church courts and taxed separately, through grants made by the clergy's own assemblies (see The Crown's revenues). The many unbeneficed priests who sang masses for the dead for a yearly wage had that wage capped by statute at 7 marks, and a parish priest's at 8 (2 Hen. V st. 2 c. 2).
* Freeman of a town (citizen or burgess). A man admitted to a town's freedom could keep a shop, take apprentices, vote in its assemblies, and trade free of toll across the kingdom where the town's charter gave that. In London the freedom was got by patrimony, by a completed apprenticeship of at least seven years to a citizen, or by redemption, a payment. About a quarter of the City's adult men had it in this period, against about three-quarters a century later (Barron 2004; Rappaport 1989). The rest of the English were foreigns to the town.
* Alien. A person born outside the king's allegiance. An alien paid customs at a higher rate, could not keep a shop, could not hold land without letters of denization from the king, and from 1440 paid a poll tax of his own (see The Crown's revenues). The first collection, in 1440, listed about 16,000 aliens in England, among them the Flemings, Dutch and Germans who worked in London and the east-coast towns as beer brewers, goldsmiths, tailors, shoemakers and servants, and the Italian merchants (Ormrod, Lambert and Mackman 2019; Bolton 1998). In London and its suburbs they numbered about 3,500, at least 6% of the population (Bolton 1998). The status fills the place that the status of Jew holds in the High Medieval France sketch: one with its own levies and its own exclusions from occupations.

Jews had been expelled from England in 1290 and from the kingdom of France in 1394. They lived under their own levies and restrictions in the Iberian kingdoms, Italy and Germany, where several cities expelled them in this period. Slavery continued in Mediterranean cities: households in Genoa, Venice and Florence kept slaves, most of them women from the Black Sea (Origo 1955), and from the 1440s Portuguese ships brought enslaved Africans to Lagos and Lisbon. England had neither. The ruleset includes both statuses for the towns that call for them.

### Households

* Households were small. The sketch starts at a mean of 4 in the country and 3.5 to 4 in town (estimate from the poll tax of 1377 and later listings; Goldberg 1992).
* Service was a stage of life. Young people of both sexes left home in their teens to live and work in another household as servants or apprentices until they married, which women in the towns did in their early to middle twenties (Goldberg 1992). Servants were perhaps a fifth to a third of a town's people over 14, and a third of its households kept one or more. The sketch starts with 25 to 35% of urban households and 15 to 25% of rural ones holding a resident servant or apprentice (estimate).
* Elsewhere marriage was earlier. In Tuscany in 1427 women married at about 18 and men at about 30 (Herlihy and Klapisch-Zuber 1985). Age at marriage and the share of the young in service are parameters of the region.

### Occupations

No source of this period lists London's working people as the taille roll of 1292 lists those of Paris. The nearest are a list of 111 crafts practised in the City that the Brewers' Company's clerk wrote down in 1422 (Unwin 1908), the registers in which York and other towns enrolled new freemen with their trades (Swanson 1989), and the poll tax returns of 1379 to 1381, which give occupations for some towns two generations earlier.

The groups of occupations are those of the High Medieval France sketch. The differences that matter:

- food and drink: brewers of ale, many of them women working at home, and brewers of beer, fewer and larger; maltsters; innkeepers, whose inns lodged travellers and their horses on every main road and were among the largest buildings of a small town; cooks and piebakers;
- cloth: clothiers, who bought wool, put it out to be carded, spun, woven, fulled and finished by people working at piece rates in their own homes, mostly in the country, and sold the cloth (see What the mechanisms must express); and shearmen, fullers, dyers and weavers;
- trade: mercers, who dealt in linen, silk and small wares and exported cloth; grocers, in spices and dyestuffs; drapers, in woollen cloth; staplers, in wool; fishmongers, vintners, ironmongers and haberdashers;
- law and writing: attorneys, scriveners and the clerks of the courts, numerous in London and Westminster;
- clergy: beneficed priests, and the larger number of chaplains serving chantries, fraternities and households.

In the reference town, perhaps a fifth to a third of household heads work land around it, and the rest follow the trades of a market town (estimate).

### Working hours

* The working day ran from dawn to dusk in winter and from about five in the morning to seven or eight in the evening in summer, with breaks for meals and, in summer, for sleep after dinner. A statute of 1495 wrote those hours into law; it is later than the period but describes its practice. At 51.5° N daylight is about 16½ hours at midsummer and a little under 8 at midwinter. The ruleset derives daylight from the date and the town's latitude, and paid hours from daylight less breaks, as in the High Medieval France sketch.
* The wage statutes set lower daily rates from Michaelmas to Easter than from Easter to Michaelmas, for the shorter day.
* Holy days are in the calendar above.

The days a person works are a result of the simulation, as in the other sketches. This period adds a complication. With wages high and food cheap, many wage-earners chose not to work every day they could: employers and parliaments complained that labourers would not serve by the year and worked only until they had earned what they wanted (Hatcher 1998; Dyer 1989). As a calibration check, a fully employed building worker was paid for at most about 250 days a year, and many for well under 200 (estimate). The ruleset has to be able to express a household that stops offering labour once its wants are met (see What the mechanisms must express).

### Wages

Money wages were high and flat. The starting values:

- Labourer in the country: 4 pence a day without food, or 2 pence with it.
- Building craftsman in the country, a mason, carpenter or tiler: 6 pence a day without food, or 4 pence with it (Phelps Brown and Hopkins 1955).
- Craftsman in London: 8 pence a day from the 1430s, from the weekly payments of the Bridge House (Munro 2005). Labourer in London: about 5 pence a day (estimate).
- Harvest work: a mower 6 pence a day without food and a reaper 5 pence (23 Hen. VI c. 12).
- Farm servant hired by the year, a ploughman, carter or shepherd: board and lodging, clothing worth 4s, and 20s a year; a common servant in husbandry 15s; a woman servant 10s (23 Hen. VI c. 12).
- Chaplain: 7 marks a year (£4 13s 4d).
- Apprentice: keep, and no wage.

At 0.3 penny a kilogram for wheat, a country labourer's day buys about 13 kg of wheat, against about 5 kg in the High Medieval France sketch. In the ruleset's base unit a labourer's day in the country is 400 units.

### Terms of hire and the labour laws

The terms of hire are those of the High Medieval France sketch: by the year with keep, by the term of an apprenticeship, by the day, by the year in money, and by benefice. Work paid by the piece, the usual way in the cloth trade, is stylised as work by the day at a rate that matches the piece rate.

England added a body of law, begun with the Ordinance of Labourers of 1349 and restated at intervals, that the justices of the peace enforced at their quarter sessions.

* Maximum wages. The statute of 1445 (23 Hen. VI c. 12) set the highest yearly wage for each kind of farm servant and the highest daily wage for each kind of building worker and harvest worker, with and without food, in summer and in winter. Its day rates for craftsmen and labourers without food were a little below the 6 pence and 4 pence actually paid, so the law bound loosely.
* Compulsory service. A man or woman under 60 with no craft and no land enough to live on could be made to serve by the year whoever required it, and a servant could not leave before the end of the term or leave the district without a testimonial.
* Entry to crafts. A statute of 1406 forbade parents with less than 20s a year in land to apprentice a child in a town, to keep labour on the land. London was exempted in 1429.

The ruleset expresses the wage law as a ceiling on the wage an occupation may be paid, with a parameter for how far actual wages exceed it, and compulsory service as a rule that sends a household with no land and no trade into yearly service. In the design's first version wages are fixed by the ruleset, so the ceiling matters only once wages respond to supply.

France had no such law. Elsewhere in the region towns set wages for their own building trades and day labour.

### Guilds and companies

Crafts and trades in the larger towns were organised in sworn bodies, as in the High Medieval France sketch. London is the worked example.

* The City had about a hundred crafts, called misteries, of which the richest were coming to be called companies. From the 1390s the greater ones obtained royal charters that made them corporations able to hold land: the Mercers, Grocers, Drapers, Fishmongers, Goldsmiths, Skinners, Tailors, Vintners, Brewers and others had them by the 1450s (Unwin 1908; Barron 2004).
* A company had two ranks. The livery, the richer masters who wore the company's gown, chose the master and wardens. The yeomanry or bachelors, the journeymen and small masters, paid their dues and had little say.
* The companies were the gate to the freedom of the City. A man became a citizen through a company, by serving an apprenticeship of at least seven years to one of its members and being enrolled at the Guildhall, or by paying a fine.
* The wardens had the right of search: to inspect the work and wares of everyone in the trade, members or not, and to fine and seize. The Goldsmiths' search ran to the fairs of the kingdom.
* Members paid a fee on entry, a fee to enrol each apprentice, and quarterage, a few pence each quarter. The sketch starts at 3s 4d to 20s for entry by apprenticeship, £1 to £20 for entry by redemption, and 1s to 2s a year in quarterage (estimates; the companies' own accounts give the figures for each).
* The companies spent on a hall, feasts, a priest and masses for dead members, an almshouse for decayed ones, and, when the City required it, on men for the watch, soldiers, and their share of the City's levies and loans.

The ruleset expresses a company as the craft guild of the High Medieval France sketch with three additions: a status, the freedom, that only it confers; a right of search over non-members; and property of its own, with rents that pay for its almshouse and priest.

Liberties broke the companies' hold. The precinct of St Martin le Grand, inside the walls, and other church precincts lay outside the City's jurisdiction, and alien and unfree craftsmen worked there beyond the wardens' reach.

Fraternities were as common as crafts. Every town and most villages had religious guilds that paid for lights, a priest and the burial of members, and 150 to 200 are known in London's parishes from the later Middle Ages (Barron 1985). In a town without self-government a fraternity could hold property, keep the bridge, the almshouse and the school, and act as the town's government in all but name, as at Stratford-upon-Avon and Abingdon.

In the reference town the food trades are regulated through the assize and the court leet, and there are no craft companies.

### Institutional households

* Religious houses. London had over thirty in and around it: the cathedral of St Paul's with its canons and many chantry priests, priories and nunneries, five houses of friars, and the Charterhouse. They were corporate actors with estates as well as households, and held much of the City's house property (see Who owned urban property). The reference town may have a small priory or a friary of 5 to 20.
* Hospitals. St Bartholomew's, St Thomas's in Southwark and St Mary without Bishopsgate, the largest with about 180 beds, took in the sick poor, travellers and women in childbirth; St Mary of Bethlehem took the insane. Leprosy was retreating, and many leper houses stood empty or had become almshouses (Rawcliffe 2013).
* Almshouses. The new foundation of the period: a house for a fixed number of poor old people, often thirteen, each with a room and a weekly allowance, under rules to pray for the founder. Richard Whittington's executors founded one in London in 1424 for thirteen, kept by the Mercers. It is an institutional household with a fixed number of places and an endowment, kept by a company, a fraternity or trustees.
* Chantries and colleges. A chantry was an endowment that paid a priest to say mass for the founder's soul, for a term of years or for ever. A college was a community of such priests, sometimes with a school or scholars. Henry VI founded Eton in 1440 and King's College, Cambridge in 1441. In the simulation a chantry is an endowed office and a college an institutional household.
* The Inns of Court and Chancery. London's law schools stood between the City and Westminster: four Inns of Court and ten Inns of Chancery. Sir John Fortescue wrote about 1470 that the smallest Inn of Court had about two hundred students and each Inn of Chancery at least a hundred, most of them young men of gentle birth (De laudibus, ch. 49). His numbers are thought to be too high. They fill the place of the university in the High Medieval France sketch.
* Garrisons. English towns had none, apart from the Tower of London, with its constable, the royal armoury and the mint. The Crown's garrisons were on the borders: Calais, with about 750 men in peacetime, and Berwick and the castles of the Scottish march (see Military service).
* The royal household. The king's household was the largest in the kingdom: it was put at 1,200 people in 1449, and an ordinance of 1454 cut it to a few hundred. It is an institutional household kept by the Crown, and it lived mostly at Westminster and at the palaces within a day's ride of it (see The travelling court and parliament).
* Great households. A duke's or an earl's household numbered 100 to 250, a bishop's or a rich knight's 20 to 80 (Woolgar 1999). The lords and bishops kept town houses, called inns, in and around London, about forty-five of them, to which the household came when its lord had business at court or in parliament (Barron 1995).

## Classes

A class is a household's social standing. It governs the household's dwelling, consumption, make-up and ladder of wants, and it is separate from status. The ruleset has the seven classes of the High Medieval France sketch, with their numbers changed for a country where labour was scarce and land was not. The English of the period named the ranks themselves: a statute of 1413 required legal documents to give each party's estate, degree or mistery, and from then on men appear in the records as knight, esquire, gentleman, yeoman, husbandman, labourer, or by their craft. Incomes below are for a household fully employed or with its full holding, as a check, and all shares of households are estimates.

The classes, in order of precedence from lowest to highest:

1. The destitute. Defined by the lack of an occupation or holding: beggars, the sick and old without kin, and vagrants, among them in the 1450s soldiers and settlers come home from the lost lands in France. Income: alms. Dwelling: a bed in a lodging house, an almshouse place, or none. Where: suburbs, church doors and bridges. Share of households: about 3 to 5% in the reference town and 5 to 10% in a large city, lower than in 1300 because work was easy to find.
2. Labourers, servants and cottagers. Day labourers, porters, carters without a team, and cottagers with a house and up to about 2 ha. Income: about £3 to £4 a year in the country at 3½ to 4 pence a day and about £5 in London at 5 pence, fully employed. Wealth: a few pounds in goods; many had a cow or a few sheep. Dependants: rarely any. Dwelling: a cottage, or in a city a room or two. Where: back lanes, alleys behind the street frontage, suburbs. Share: about 25% in the reference town and 25 to 30% in a large city.
3. Smallholders. Households with about 2 to 8 ha, half a yardland or less, which feeds them but leaves little to sell, so that they also work for wages or at a by-trade such as spinning, weaving, brewing or carting. Income: their food and £1 to £3 in money (estimate). Dwelling: a cottage or small house with a yard. Where: villages and the edges of a town. Share: about 10% in the reference town and almost none in a large city.
4. Artisans, small traders and lesser clerks. The crafts, shopkeepers, alewives and small brewers, carters with a team, and the chaplains, scriveners and clerks who live on a modest wage. Grades: apprentice, journeyman and master. Income: a journeyman £5 to £6 a year in the country at 5 to 6 pence a day and about £8 in London at 8 pence, fully employed; a master of a common craft £6 to £20; a chaplain £4 13s 4d to £6. Wealth: tools and stock, and for many masters the lease of a house. Dependants: one or two apprentices or servants. Dwelling: a house with a shop on the street, of two or three storeys in a city. Where: the frontages of the streets of their trade and the market. Share: about 40% in the reference town and 40 to 45% in a large city.
5. Husbandmen and yeomen. A husbandman holds a yardland or two, about 12 to 25 ha, enough to feed the household and sell a surplus. A yeoman holds more, by freehold, copyhold or lease, often the lease of a lord's demesne of 60 ha or more, and employs servants; Fortescue thought £5 a year a fair living for a yeoman (Governance, ch. 12). Income: a husbandman his food and £1 to £3 in money, a yeoman £5 to £20 or more (estimates from the holdings and prices in this sketch, and Dyer 1989). Wealth: plough team, sheep and cattle, stored grain, and brass and pewter in the house. Dependants: one to four farm servants hired by the year. Dwelling: a farmhouse with barns and yard. Where: villages, and a few on the edge of a town. Share: about 8% in the reference town and none in a large city; in a village, a third to a half.
6. Notables. Merchants; masters of the richer crafts, such as goldsmiths and brewers of the larger sort; innkeepers; attorneys, scriveners with a practice, and physicians; the officers of lords, the Crown and the town; and the beneficed clergy, a rector or vicar with £8 to £20 a year. Income: £10 to £100 a year in the reference town; in London a merchant of the livery of a great company might be worth several hundred pounds in goods (Thrupp 1948). Dependants: two to six servants and apprentices. Dwelling: a whole house, often with a hall, parlour and warehouse. Where: the main streets and the market place. Share: about 10% in the reference town and 12 to 15% in a large city.
7. The great: the ruling family, the peerage, the great clergy, the gentry and the aldermanic class. Grades, which order precedence within the class, from highest: royal; peer, a duke, earl or baron; prelate, a bishop, abbot or dean; knight; esquire and gentleman; and patrician, the aldermen and richest merchants of a city. Income from land, from the tax of 1436 (Gray 1934): 51 lay peers averaged £865 a year, 183 greater knights £208, about 750 lesser knights £60, about 1,200 esquires £24, and some 5,000 lesser gentlemen and rich yeomen had £5 to £19. A bishop had from a few hundred pounds to nearly £4,000, the bishop of Winchester's income. A London alderman had to be worth £1,000 in goods. Dependants: households of 5 to 20 for a gentleman or esquire and up to 250 for a duke (Woolgar 1999). Dwelling: a manor house or castle in the country; in a city a great house round a courtyard. Where: on their estates; in a city on large plots off the main streets, by the river, or in the suburbs. Share: about 2% in the reference town and 2 to 3% in a large city, counting the gentry's and lords' town houses only when they are occupied.

No source of the period gives the shares of the classes. The sources to calibrate them against are the tax on incomes from land of 1436, the assessment of London's landholders of 1412 (both used by Thrupp 1948), the alien subsidy rolls, and, though later, the subsidy of 1524–25, which assessed most households in most towns.

The ruler is placed as in the High Medieval France sketch: the Crown is a corporate actor, the king's family a household of the great class at the royal grade, and the royal household an institutional household kept by the Crown.

Ladders of wants. A household spends on needs first, then climbs its class's ladder as far as its money goes. The ladders are longer at the bottom than in 1300:

- The destitute and labourers: bread, ale, fuel and rent, then meat and fish, then clothing and shoes, then a brass pot, bedding and a few pewter dishes.
- Smallholders, husbandmen and yeomen: seed, rent and tithe, then bread, ale and fuel, then animals and iron tools, then meat, clothing, brass and pewter, then more land, a larger house, and for a yeoman a son's apprenticeship or schooling.
- Artisans and lesser clerks: bread, ale, rent and fuel, then meat and fish, then clothing and shoes, then the tools and stock of the trade, then household goods, then membership of a fraternity.
- Notables: the above in larger amounts, then wine, spices, fine woollen cloth and furs, wax candles, servants, glazed windows and a chimney, then plate, the livery of a company, house property, land, and masses for the soul.
- The great: all the above, then silk cloth, plate and jewellery, books, horses, a following of servants and retainers in livery, building, and the foundation of a chantry, a college or an almshouse.

A household drops the goods at the top of its ladder first when prices rise or income falls, which is how a dearth reaches ale and meat before bread (see Consumption per head). Parliament tried to fix part of the ladder by law. A statute of 1463 (3 Edw. IV c. 5) said what cloth, fur and ornament each rank might wear, with fines for dressing above one's degree. It was little enforced, and the ruleset expresses such a law, where a town calls for it, as a cap on the goods a class may buy.

How class is fixed. A household's class is set by the occupation and tenure of its head, re-evaluated yearly, as in the High Medieval France sketch. Movement between classes was easier than in 1300, and wealth and land carried a household upward by steps the period recognised:

- A husbandman who took on a second and third holding, or the lease of a demesne, became a yeoman.
- A yeoman's son apprenticed in London could become a merchant, and a merchant who bought land and lived on its rents became a gentleman. Geoffrey Boleyn, a Norfolk yeoman's son, was a London mercer, mayor in 1457–58, and the buyer of the manors of Blickling and Hever.
- A man with land worth about £10 a year who did no manual work passed as a gentleman, one with £20 could be a justice of the peace, and one with £40 could be made to take knighthood or pay a fine. The sketch starts the thresholds there.
- The peerage was entered by the king's summons or patent and inherited by the eldest son. It is a status, and its households are in the great class whatever their wealth.

Precedence and wealth diverge as in the High Medieval France sketch: a gentleman of £10 a year takes precedence over a merchant worth many times as much, and a chantry priest poorer than a journeyman is still a cleric.

## Tenure

The tenures, levies and obligations in this and the next two sections are stylised forms of those found across Latin Europe in the period. Each is given in its general form, with England, and London and its region, as the worked example and the source of starting values. The names are English, with equivalents where they help in reading sources.

### Kinds of tenure

* Freehold. Land held for ever for a small fixed rent, freely sold and inherited, and protected by the king's courts. It is the fixed-rent hereditary tenure of the High Medieval France sketch without the fee on sale: a freeholder paid a relief, usually a year's rent, on inheriting, and nothing on a sale. A freehold worth 40s a year gave its holder a vote for the county's members of parliament.
* Customary tenure, or copyhold. Land held of a manor "at the will of the lord according to the custom of the manor", with the tenant's title a copy of the entry in the manor's court roll. It is what villein tenure had become: the labour services were gone and the tenant paid a money rent fixed by custom. On taking the holding the tenant paid an entry fine, and at death the lord took a heriot, the best animal or a sum of money. Parameters: rent, the fine and whether it is fixed or at the lord's will, the heriot, and whether the holding is heritable or held for lives or a term of years. In this period fines were low, often a year's rent or less, because lords needed tenants more than tenants needed land. From the later fifteenth century the king's courts, Chancery first, began to protect copyholders against their lords.
* Lease. Land or houses let for a term of years at a money rent. The great estates had leased out their demesnes, whole or in parcels, for terms of 7 to 20 years or more; on the archbishop of Canterbury's estates every one was leased by 1450 (Du Boulay 1965). Parameters: term, rent, who repairs the buildings, and whether the lessor supplies the stock: in a stock-and-land lease the lessee took over the flocks and herds and returned as many at the end. This is the lease of the High Medieval France sketch, grown from a minor tenure to the usual way a large farm was held.
* Burgage. A house or plot in a town, held for a small fixed rent, freely sold, and in London and many boroughs freely left by will, which freehold land in the country could not be.
* Military tenure. Land held of the king or a lord by knight service, the fief of the High Medieval France sketch. The service had lapsed, but the incidents had not: when a tenant died leaving an heir under age, the lord took the land's revenue until the heir came of age and could sell the heir's marriage. Wardships were a large part of the Crown's income from its tenants and were bought and sold. Landowners avoided them by conveying their land to trustees to hold to their use, which also let them leave it by will.
* Mortmain. A church, town, guild or company could acquire land only with a licence from the king, bought for a fine, because a body that never dies never pays the charges due on a death. It is a charge on a change of holder whose trigger is the kind of buyer.
* Sharecropping. Rare in England. In Tuscany the mezzadria, a share lease of a compact farm for half the crop with the owner supplying the house and part of the stock, was by this period the usual tenure around Florence (Herlihy and Klapisch-Zuber 1985), and share leases spread in western and southern France as lords resettled land emptied by war.
* Allod. None in England, where all land was held of the king. A parameter of the region, as in the High Medieval France sketch.

Serfdom is a status of person rather than a tenure, as in the High Medieval France sketch. The ruleset keeps tenure and status separate, and lets a levy depend on both.

Where land had been abandoned, lords competed for tenants, and tenures moved in the tenant's favour everywhere in the region. English lords cut rents and fines and repaired their tenants' houses at their own cost. In Normandy, the Paris basin and the Bordelais, lords resettling deserted land after the war offered it for a light fixed rent in perpetuity (Bois 1976; Fourquin 1964). So the terms of a tenure are parameters that a lord may change to fill vacant holdings.

### Common rights and enclosure

Common rights are those of the High Medieval France sketch: pasture on the fallow, the stubble and the waste, wood for fuel and repairs, and pannage for pigs, each held by a set of households over land they do not hold. In open-field villages the manor court made by-laws for them, and set a stint, the number of animals a holding of each size could put on the common (Ault 1972).

A lord or a large tenant who gathered a village's holdings into one hand could end the common rotation, hedge the fields and put them down to grass for sheep, and the village's remaining households lost their pasture and their work. John Rous, a Warwickshire priest, petitioned the parliament of 1459 against it and later listed the villages of his county that had been emptied, several dozen of them (Rous c. 1486; Beresford 1954). Most of the desertions of this period came from slow shrinkage rather than eviction (Dyer 2005). The ruleset expresses enclosure as an action a holder may take when it holds all, or a set share, of a rural unit's arable: it converts arable to pasture, removes the common rights over it, and lowers the labour the unit needs.

Elsewhere in the region, the great example of a common right is the Mesta of Castile, the association of the owners of migrating flocks, which held rights of way and pasture along sheep-walks hundreds of kilometres long and paid the Crown a toll on each flock (Klein 1920).

### The manor

A manor is the seigneurie of the High Medieval France sketch in its English form, and by this period most of what it gave its lord was rent. It combines some or all of:

- a demesne, leased to a farmer for a money rent;
- freehold and customary tenures, paying fixed rents, entry fines and heriots;
- a court, held by the lord's steward every three weeks or twice a year, which recorded transfers of customary land, made by-laws for the fields, and, where the lord had the right, punished petty offences and breaches of the assize of bread and ale;
- a mill, leased to a miller; the tenants' duty to grind there was little enforced, and many mills had fallen out of use (Langdon 2004);
- woods, a warren, a fishery, a market or a fair, leased or kept in hand.

Its officers were a steward, usually a lawyer who served several lords; a bailiff or rent collector; and a reeve or other officers chosen by the tenants. The accounts of the period carry two lines that those of 1300 lack: decayed rents, for holdings let below their old rent or not let at all, and arrears, for rents the collector could not get in. Rents fell on most estates from the 1430s to the 1460s or later, on some by a fifth or more (Hatcher 1996; Dyer 1968). Starting values: arable let at 4 to 12 pence an acre a year, 10 to 30 pence a hectare; a yardland at 10s to 20s a year; meadow at several times the rent of arable (estimates from Dyer 1989).

In the simulation a manor is a corporate actor's or a household's right to these rents and profits over a set of rural units or parcels, and its demesne is an establishment run by its lessee.

### Who owned urban property

English towns were not divided among lordships as Paris was. A borough's houses were held in burgage of the king or of the town's lord for small fixed rents, and the owner of a house was in practice its freeholder.

London is the worked example. Its houses were owned by citizens and gentry, by the religious houses and hospitals, by parish churches and fraternities, by the companies, and by the Bridge House, the trust that kept London Bridge. The share held by institutions had grown for two centuries, as owners left houses to the church to pay for masses and to the companies and the bridge for their works, and in the central parishes they held most of the property (Keene 1985a). Many houses also carried quit-rents, old fixed charges owed to someone other than the owner, as Paris houses carried rentes.

Institutions let their houses at will or by the year, and from the fifteenth century by leases of ten to forty years under which the tenant did the repairs. In the reference town most houses are occupied by their owners or held on long leases; in London most households rented (estimate).

### Dwellings and rents

A dwelling is a kind of building and a share of it. Each class seeks the dwellings listed under Classes, and the ruleset gives a rent for each share in each kind of town. Rents in London fell with its population after 1348 and stayed low and roughly level through the fifteenth century (Keene 1985a). In 1461–62 the Bridge House lost about a tenth of its rents to houses standing empty for lack of tenants (Harding and Wright 1995). The starting values are estimates to be refined from Keene (1985a), the Bridge House rentals (Harding and Wright 1995) and Schofield (1995):

- a bed at a lodging house or inn in London: a halfpenny to a penny a night;
- a room or a one-room cottage in an alley in London: 4s to 8s a year;
- a small house of two rooms in London: 8s to 20s a year;
- a house with a shop on a London street: £1 to £3 a year, and on Cheapside or the bridge more;
- a merchant's great house in London: £4 to £10 a year;
- a house in the reference town: a third to a half of the London rent for the same size, with a cottage at 2s to 5s a year.

At those rents a London labourer's room costs 4 to 8% of a full year's wage.

### Rent-charges, annuities and corrodies

* A rent-charge is the rente of the High Medieval France sketch: a perpetual annual payment secured on a property, which passes with it. In England new ones were made less often than in France, and many old ones had become worthless as the houses they were charged on decayed.
* An annuity is a yearly payment for life or a term, charged on a lord's lands or revenues. Lords paid annuities to the gentlemen and lawyers they retained (see Retaining).
* A corrody is board and lodging for life in a religious house, bought for a lump sum or granted by the house's patron. It is a way of buying a pension, and a place in an institutional household.

Credit ran mostly through sales. Wool was sold at Calais for part cash and the rest in bills payable at the next two or three Brabant fairs, and cloth, wine and groceries passed from importer to shopkeeper to customer on credit of months (Hanham 1985; Nightingale 1995). A debt could be registered before the mayor of a staple town, which let the creditor seize the debtor's goods and land on default.

## Taxation and transfers

Every levy is written as who gives what to whom, on what base, at what rate, when, and how it is collected.

### Manorial dues

The dues of a manor are those of the High Medieval France sketch's seigneurie, most of them lighter or gone.

* Rents of assize and customary rents: the tenant pays the lord a fixed sum per holding, at two or four of the quarter days, collected by the lord's bailiff or rent collector.
* Entry fine: an incoming customary tenant pays the lord a sum on taking the holding, by inheritance or purchase; starting at one year's rent.
* Heriot: at a customary tenant's death the lord takes the best animal, or a fixed sum.
* Relief: a freeholder's heir pays one year's rent.
* Suit of mill: tenants grind at the lord's mill and give the miller a share of the grain, one-sixteenth to one-twenty-fourth. Enforced on few manors by this period.
* Fines of the manor court, including the fines on brewers and bakers under the assize.
* Labour services: commuted for money almost everywhere. A few days at harvest survived on some manors. Elsewhere in the region the range of the High Medieval France sketch applies.
* The incidents of serfdom, chevage, the fine for a daughter's marriage, and tallage, on the few who still owed them.
* Wardship: on land held by military tenure, the lord takes the revenue of the holding while the heir is under age.

### The tithe

The tithe in the country is that of the High Medieval France sketch: a tenth of the crop, the wool and the young animals, taken in the field or the fold, owed by every cultivator to the rector of the parish. In England the rate was a full tenth. About a third of English parish churches had been appropriated to monasteries, colleges and cathedrals, which took the tithes of grain as rector and paid a vicar from the small tithes and offerings. Tithes were commonly leased to a farmer for a fixed sum, the same mechanism as in the High Medieval France sketch.

Towns had no harvest to tithe, and the Church's claim to a tenth of the profits of trade and wages was hard to collect. London is the worked example of the alternative: a householder owed the parish an offering for each ten shillings of the yearly rent of the house, on every Sunday and on a list of feast days, which came to about 3s 5d in the pound, about 17% of the rent. The citizens disputed the rate through the 1450s (Thomson 1963). It is a levy on the rent of a dwelling, paid by the occupier to the parish.

### Town revenues

A self-governing English town lived on a narrower set of revenues than a continental one.

* The fee farm. A chartered borough paid the king, or its lord, a fixed sum each year for ever in place of the rents, tolls and court profits he had once collected there, and collected those itself. London and Middlesex paid £300, for which the City's two sheriffs answered from their own pockets if the revenues fell short. The fee farm is the farm of a revenue of the other sketches, held by the community itself and without a term. Towns that had shrunk since the sum was fixed found it heavy, and in this period many petitioned the Crown, pleading poverty, to have it reduced (Dobson 1977).
* Rents of the town's own property: houses, shops, market stalls, quays and common land.
* Tolls and dues: on goods entering by the gates or landed at the quays, for weighing and measuring, and for stalls in the markets. A town's own freemen were exempt, and so were the freemen of any town whose charter freed them of toll throughout the kingdom, as London's did. Kings also granted towns tolls for a term of years for a stated work: murage for the wall, pavage for the streets and pontage for a bridge.
* Fees for admission to the freedom and for enrolling apprentices, and the fines of the town's courts.
* A direct tax when the town needed one. London raised money for a loan to the king, for soldiers or for a public work by levying a fifteenth, a sum divided among the wards by fixed quotas and within each ward among householders by assessors (Barron 2004). This is the apportioned lump-sum levy of the High Medieval France sketch.

English towns had no excise. On the continent the towns of Flanders, Brabant, Holland and Germany drew most of their income from excises on beer, wine and grain, and borrowed against it by selling annuities for lives or in perpetuity, while the Italian cities taxed assessed wealth and funded their debts: Florence's catasto of 1427 required every household to declare its property, debts and dependants, and taxed the net (Herlihy and Klapisch-Zuber 1985). The ruleset's sales tax and rente express the first, and an apportioned levy on assessed wealth the second.

A town spends on its officers' fees, its walls, gates, bridge, quays and conduits, its fee farm, gifts to the great, and the costs of lawsuits and of getting and defending its charters.

The form of town government varies as in the High Medieval France sketch. In England:

- A borough with a mayor or bailiffs, a small council of aldermen who served for life, and a larger common council, chosen by and from the freemen. From 1440 the Crown granted towns charters of incorporation, which made the town a legal person able to hold land and to sue, and the largest were made counties in their own right, with their own sheriffs.
- A town under a lord, governed through the lord's steward and the manor or borough court, sometimes with a fraternity doing what the lord's court did not (see Guilds and companies).

### The Crown's revenues

The Crown is the prince of the High Medieval France sketch, a corporate actor distinct from the king's family. Its revenues in the 1450s:

* Crown lands and feudal incidents: the rents of the royal estates and the duchy of Lancaster, the sheriffs' farms of the counties, the fee farms of towns, and the wardships and marriages of the heirs of tenants by military tenure. Much of it had been granted away, and parliament passed acts to take the grants back in 1450, 1451 and 1455.
* Customs (see the next section): the largest single revenue, about £28,000 to £31,000 a year in the 1430s and 1440s (Brayson 2013), and less in the 1450s as exports fell.
* The lay subsidy, the fifteenth and tenth. A grant by parliament of a tax that had once been a fifteenth of movable goods in the country and a tenth in the towns. Since 1334 each town and village had owed a fixed sum, which its own people divided among themselves, so the tax was an apportioned lump sum with a known yield: about £37,000 for a whole fifteenth and tenth. From 1433 parliament remitted £4,000 of it, and from 1446 £6,000, to towns and villages too decayed to pay, which left about £31,000 (Brayson 2013). London's quota was 1,100 marks, £733 6s 8d. Parliament granted it only for stated needs, and in the 1450s rarely.
* Experiments in direct taxation: a tax on incomes from land in 1436, graduated by income; another in 1450, which largely failed; and the poll tax on aliens from 1440, at 16 pence a year for a householder and 6 pence for others, with far higher rates added later for alien merchants, 40s a year for a householder from 1453.
* The clerical tenth: a tenth of the assessed value of church benefices, granted by the clergy's own convocations.
* Loans, from the City of London as a body, the merchants of the Staple, bishops and Italian merchants, repaid by assignment on future customs and subsidies. Parliament was told in 1449 that the king owed £372,000, and in 1450 that his household cost £24,000 a year against an ordinary income of £5,000 (Brayson 2013).
* Purveyance. The king's purveyors took food, fodder and carts for the royal household at prices they set and often did not pay. It is the compulsory purchase of the High Medieval France sketch, and it was among the grievances of the rebels of 1450.
* Duties on particular goods: the coinage of tin, a duty paid on every block before it could be sold, 40s on a thousand pounds of tin in Cornwall and less in Devon (Hatcher 1973), and the alnage, a few pence on every cloth offered for sale, collected with the sealing of the cloth and usually farmed.

France is the contrast. Charles VII made the taille a permanent royal tax from 1439, assessed on commoners by royal officers and no longer granted for an occasion, and used it to pay the first standing companies of cavalry (see Military service). With it went the aides, a sales tax of a twentieth on most goods and more on wine sold retail, and the gabelle, under which salt could be bought only from royal storehouses at a price that included the tax, and in some provinces each household had to buy a set amount (Wolfe 1972). Castile's alcabala was a sales tax of a tenth. The ruleset expresses the taille as an apportioned levy with exemptions by status, the aides and alcabala as a sales tax, and the gabelle as a monopoly of sale with a compulsory purchase.

### Customs

A customs duty is a levy on goods passing a gateway to or from the outside world, at a rate that depends on the good, the direction and the status of the merchant. The English customs are the worked example.

* Wool paid the ancient custom of 6s 8d a sack for an English merchant and 10s for an alien, and on top of it a subsidy granted by parliament, 33s 4d a sack for an Englishman and 53s 4d for an alien from 1437, with the alien's rate raised to 100s in 1453 (Brayson 2013). For an Englishman the two came to 40s on a sack commonly worth £4 to £8, a quarter to a half of its value. The schedule of prices that parliament set in 1454 ran from 50s a sack for Sussex wool to £13 for the best wool of Leominster, with good Cotswold wool at £8 6s 8d (Munro 1978).
* Cloth paid by the piece: 14 pence on a cloth of assize for an English merchant, 12 pence for a merchant of the Hanse and 2s 9d for other aliens, a few per cent of its value. The difference between the two duties is why England came to export its wool as cloth.
* Wine paid tunnage, 3s a tun, and all other goods poundage, 12 pence in the pound of their value. Aliens paid a further 3 pence in the pound.
* The duties were collected in each port by royal collectors, with a controller to check them and searchers to catch smuggling.
* Wool went only to Calais, where the Company of the Staple sold it. The Crown assigned the wool customs to pay the Calais garrison, and when it fell behind the merchants of the Staple lent the money and repaid themselves from the customs.

Exports in the middle of the century, from the customs accounts (Carus-Wilson and Coleman 1963): about 8,000 to 9,000 sacks of wool a year, a quarter to a third of the level of 1300, and about 53,000 cloths a year in the 1440s, falling to about 37,000 in the 1450s and 33,000 in the 1460s. London shipped about two-fifths of the cloth at the start of the century and three-fifths at its end.

Tolls inside England were light, and the freemen of chartered towns were exempt from most. On the continent they were not: the Rhine had dozens of toll stations, the king of Denmark took a toll from 1429 on every ship passing the Sound into the Baltic, and towns such as Cologne held staple rights, under which goods passing by had to be unloaded and offered for sale there. The ruleset's per-load toll and its rule that a good must pass through a named market express these.

### The travelling court and parliament

The king's household was less often on the move than in 1300. It lived mostly at Westminster and at Windsor, Sheen, Eltham and Greenwich, all within a day of London, and it is a standing institutional household there, the City's largest single customer. Purveyance applied within a set distance of wherever the court lay. In the later 1450s the court spent long periods at Coventry and Kenilworth.

Two other gatherings work as the itinerant household of the High Medieval France sketch does. The law terms brought suitors to Westminster four times a year (see Calendar). A parliament brought the lords and about 250 members of the Commons, with their servants and horses, for weeks or months, usually to Westminster but in this period also to Bury St Edmunds, Winchester, Leicester, Reading and Coventry. Parameters: the place, the season, the length of the session and the number of people and horses.

### Bequests

Much of what the rich spent on public and pious works they spent by will. By the custom of London, a citizen's goods were divided at death into three parts: one for the widow, one for the children, and one that the testator could leave freely, most of which commonly went to the soul: masses, a chantry, the parish church, the poor, prisoners, roads and bridges, the company. Property left to a company or a parish to pay for masses stayed with it as an endowment. The City's officers took charge of the portions of citizens' orphans and held the money until they came of age.

The ruleset expresses a bequest as a rule applied when a household ends by death: shares to the spouse and children, and a share transferred to corporate actors by the class's preferences. Elsewhere inheritance customs differ, and the rule's shares are parameters: freehold land in England went to the eldest son, in Kent it was divided among sons, and in parts of France and Germany among all children.

### Retaining

A lord paid fees and annuities to gentlemen, lawyers and officers who were not of his household, in return for their service and support, and gave them his livery to wear. A magnate might spend a tenth or more of his income on such fees (McFarlane 1973). It is a regular transfer from a household of the great class, or from a corporate actor, to other households, with an obligation of service attached.

### Corporate actors and their offices

A market town such as the reference town has:

- the lord, or the Crown: steward, bailiff, rent collector, and the lessees of the mill and the market tolls;
- the borough, if it governs itself: mayor or bailiffs, chamberlains who keep its money, serjeants, constables and ale-tasters;
- the parish: the priest, and two churchwardens chosen yearly by the parishioners, who kept the fabric and the goods of the church from rents, collections, and the profits of church ales, at which the parish brewed and sold ale for its funds;
- a fraternity or several: master or wardens, a priest, and sometimes an almshouse, a school and a bridge;
- a friary or small priory;
- the trustees of an almshouse or a bridge.

A large city has more of each, and London, the worked example, adds:

- the City: the mayor, chosen yearly from the aldermen; two sheriffs, chosen yearly; 25 aldermen, one for each ward, serving for life; a common council chosen by the wards; a recorder, a chamberlain and a common clerk; and in each ward a beadle, constables, scavengers who oversaw the streets, and rakers who cleaned them;
- the Bridge House: two wardens chosen by the City, with a staff of carpenters, masons and labourers, an estate of houses and rents, and the tolls of the bridge;
- about a hundred companies and misteries with their wardens, and the parish fraternities;
- the bishop of London, the dean and chapter of St Paul's, and the religious houses and hospitals, each with its own precinct and estate;
- the Crown, at the Tower, where it kept its armoury and mint, and through its officers in the port: the collectors, controllers and searchers of the customs;
- the merchants of the Hanse at the Steelyard, a privileged body of aliens with its own hall, quay and alderman, and the duty of keeping one of the City's gates, Bishopsgate, in repair; and the Venetian, Genoese, Florentine and Lucchese merchants, each nation with its consul;
- the Inns of Court and Chancery;
- outside the City's jurisdiction, the abbot of Westminster, lord of that town and of its sanctuary; the Crown's courts and offices in Westminster palace; and in Southwark the bishop of Winchester and other lords, each with a court of its own.

London thus needs the jurisdictional patchwork of the High Medieval France sketch in a different form: not lordships over parcels across the city, but a self-governing city with precincts inside it and suburbs outside it that it does not rule.

Each kind of corporate actor has a rule for its surplus and one for its deficit. The starting rules are those of the High Medieval France sketch, with these added or changed (estimates):

- The Crown pays for the household first, then garrisons, fees and annuities. It meets a deficit by leaving wages and purveyors' debts unpaid, then by borrowing against assigned revenues, then by asking parliament for a subsidy.
- A lord with falling rents cuts building and fees, lets repairs go, and grants easier terms to keep tenants.
- A town meets a deficit by leaving works unrepaired, then by a levy on its freemen, then by petitioning for a lower fee farm.
- A company, fraternity or trust spends its rents on its priest, its almsfolk and its works in that order, and in deficit admits fewer almsfolk and puts off repairs.
- A parish spends on its church, and saves for years towards a tower, a bell or a new aisle.

## Settlements and their growth

A settlement's rank is the bundle of rights it holds, as in the High Medieval France sketch, and it moves up by acquiring rights from those who hold them. The difference in this period is the direction. The founding of towns and villages had stopped by about 1300, and for a century after the Black Death most settlements in the region shrank. The actors below decided how a place lost people, held on to them, or drew them from its neighbours, and the ruleset has to express decline and recovery as fully as growth.

### Who decided

* Lords. A lord's problem was keeping tenants. He cut rents and entry fines, forgave arrears, repaired tenants' houses and barns at his own cost, let two or three holdings to one man when no one would take them singly, and leased the demesne. Where tenants could not be had he turned the land to pasture. Each choice was made manor by manor, through the steward and the manor court.
* Tenants. A tenant with money took up vacant holdings and built a farm several times the size of his grandfather's. He let the houses and barns he did not need fall down, for which the manor court fined him and ordered repairs it could seldom enforce. Tenants moved to wherever terms were better, so a manor's population turned over within a generation (Dyer 2005).
* The Crown granted what towns needed and could not get elsewhere: a charter of incorporation, the status of a county, a reduction of the fee farm, a licence to hold land, a toll for the walls or the paving, a new fair. It took a payment for each, and it could take a town's liberties back into its own hand when the town offended it, as it did Norwich's from 1443 to 1447.
* Town governments regulated building and the street, kept the walls, bridge, quays and conduits, and ran the markets. A government that wanted to draw trade built for it, as London did when it bought Blackwell Hall for the cloth market, rebuilt Leadenhall and rebuilt its Guildhall on a grand scale between 1411 and the 1440s.
* Fraternities, trusts and executors built much of what a town government did not. At Abingdon, a town ruled by its abbey, merchants of the town began two bridges and a causeway across the Thames in 1416, and the town's Fraternity of the Holy Cross kept them up afterwards. The road from the Severn towns to London then ran through Abingdon and no longer through Wallingford. Richard Whittington's executors, after his death in 1423, rebuilt Newgate gaol, built a library at the Guildhall and an almshouse, and repaired a hospital, all from his estate.
* Founders of colleges and chantries reshaped the ground they chose. Henry VI's King's College took a whole quarter of Cambridge between the high street and the river, closing lanes and removing houses, a parish church and wharves.
* Clothiers and the lords of cloth villages. Cloth-making moved to villages and small towns with water for fulling mills and no craft companies to restrict it. At Castle Combe in Wiltshire, a manor of Sir John Fastolf, clothiers and their workers filled the village and about fifty houses were built or rebuilt in his time (Carus-Wilson 1959). The lord gained rents, fines and the profits of mills; the old cloth towns lost the work.
* The inhabitants of towns. In a town with fewer people, owners threw two plots into one, turned empty plots into gardens, yards and orchards, and let rows of small houses decay. Institutions that owned house property rebuilt it as fewer and better houses, or as rows of cottages to let.

Elsewhere in the region princes and their architects began to plan towns as wholes. Pope Pius II rebuilt his birthplace as the town of Pienza between 1459 and 1462, with a square, cathedral and palaces to one design (Mack 1987). On Madeira, settled from the 1420s, the king of Portugal's captains granted land to settlers on terms of the Crown's choosing and took a share of their dues, as the locators of the High Medieval France sketch did. Both are the foundation mechanism of that sketch.

### Stages of standing

The stages are those of English boroughs. A settlement could hold several, and none was reached by size alone.

- Village. A township within a manor or divided among several, with no market, governed through the manor court.
- Market village. A village whose lord held a royal charter for a weekly market and a yearly fair. Kings granted about 1,400 market charters between 1200 and 1349, and of the places that had a market in 1300 only about two in five were still market towns in the sixteenth century (Letters 2003). The reference town's market is one that survived.
- Seigneurial borough. A place whose lord had granted burgage tenure and a borough court, and which he still governed through his steward. Its plots had been laid out to a standard: at Stratford-upon-Avon, founded by the bishop of Worcester in 1196, each was 3½ perches by 12, about 18 m by 60 m, for a rent of 12 pence a year (Carus-Wilson 1965). The reference town is at this stage or the next.
- Chartered borough. A town that held its fee farm and chose its own officers under a royal charter.
- Incorporated borough. A chartered borough with a charter of incorporation; Hull's, of 1440, was the first of the full form (Weinbaum 1937).
- County corporate. A town made a county of itself, with its own sheriffs, outside the jurisdiction of the county around it: Bristol in 1373, York in 1396, and in this period Hull, Southampton, Nottingham and Coventry.
- City. The seat of a bishop, a rank of the church and not of size.
- Cloth township. A village or small town with the population and wealth of a borough and none of its rights, such as Lavenham. It stands outside the ladder.

A settlement moved down as well. A market that drew no traders ceased to be held, though its charter stood. A borough that lost its trade kept its officers and its fee farm with fewer people to bear them, until the burden itself drove people out. A village lost households one by one until the last holdings were thrown together into a single farm. The ruleset expresses each step down as rights that lapse for want of people or money to exercise them, and each step up as a grant with a price.

### Conflicting interests

* Lords against tenants. Tenants refused old dues and services and withheld rents, sometimes as a body, and a lord who pressed them lost them to his neighbours. On the bishop of Worcester's estates tenants refused the customary fine at the coming of a new bishop for decades (Dyer 1968).
* Lords of towns against townspeople. Towns under abbeys, such as Bury St Edmunds, St Albans, Reading and Abingdon, sought self-government for centuries and were refused, because a church lord could not give away the church's rights. Their fraternities and guild merchants became governments in waiting.
* Citizens against outsiders. London's companies pressed the City and the Crown against aliens and against the liberties where they worked. Londoners attacked Italian merchants and their houses in 1456 and 1457, and the Italians threatened to leave London and trade through Southampton instead (Ruddock 1951). A long quarrel with the Hanse over its privileges ended in open war at sea from 1469 to 1474, after which the Hanse got its privileges back (Lloyd 1991).
* Town crafts against country industry. The weavers and fullers of York, Coventry and other old towns lost work to villages where no company's rules applied and labour was cheaper.
* Neighbouring markets and roads. A new market within about 11 km of an old one could be challenged as a nuisance, as the High Medieval France sketch notes from Bracton, and a bridge or a causeway could move a road, as Abingdon's did.
* The Crown against its creditors. The Crown paid Calais and its household by assigning revenues it had already pledged. In 1454 the unpaid garrison of Calais seized the wool of the merchants of the Staple in the town to force payment.

## Military service

Military obligations take the forms of the High Medieval France sketch, but by this period armies were paid, and the obligations mattered for defence and for police more than for war.

* Array. Every man between 16 and 60 was bound to keep arms according to his wealth, from a bow and arrows upwards, and to practise with them. The king's commissioners of array mustered the men of a county or a town to resist invasion or rebellion, and chose and equipped the fittest at the community's cost. It is the general summons of the High Medieval France sketch.
* Contract armies. For war abroad the Crown made contracts, called indentures, with captains, who undertook to serve with a stated number of men-at-arms and archers for a stated time at daily wages: 12 pence for a man-at-arms and 6 pence for a mounted archer, with about three archers to each man-at-arms. A soldier's pay was thus that of a skilled craftsman or better. In the simulation a soldier on campaign is a person hired at a wage by a corporate actor and absent from the household for the term.
* Contingents of towns. A town sent and paid a company of soldiers when the king asked, raising the money by a levy on its wards or crafts, and London sent men to the relief of Calais in 1436. It is the town contingent of the High Medieval France sketch.
* Ships. The king had few ships of his own. For an expedition his officers arrested merchant ships in the ports, with their masters and crews, and paid a rate for each ton of the ship and wages to the crew. Ships serving so are taken out of trade for the term.
* Watch and ward. Householders took turns at the night watch under the constable of the ward, and the gates were shut at night. London held a great armed march of the watch through the streets on the eves of Midsummer and of Sts Peter and Paul.
* Castle guard survived only as small money rents.
* Garrisons. Calais and its outlying forts held about 750 men in peacetime and more in war, at a cost in wages of £10,000 or more a year, the Crown's largest regular expense after the household (Grummitt 2001; the cost is an estimate from the sum assigned for the garrison's wages in 1466). The wool customs were pledged to it (see Customs). It is the worked example of a garrison paid from a tax on a town's trade.
* Retinues. The lords' paid followings (see Retaining) supplied the companies that fought the battles of the civil war from 1455. Those campaigns were short, and their cost to a town was a forced loan, a contingent, or a few days' provisioning of an army.

The ruleset starts watch and ward as a labour levy and the array and town contingents as military levies with commutation, as in the High Medieval France sketch.

France is the contrast, and the worked example of a standing army. In 1445 Charles VII kept the best of his captains in permanent companies of heavy cavalry, the compagnies d'ordonnance, quartered on the towns and paid from the taille, and in 1448 required every fifty hearths to equip one archer, the franc-archer, who was freed from the taille in return (Contamine 1972). The Italian states hired companies under contracts with their captains and, after 1454, kept many of them in peace as well (Mallett 1974). Guns were now part of every prince's and many towns' armament, and walls were being thickened and given gun-ports to resist them.

## Water and public works

### Wells, conduits and the river

* Most town households drew water from wells, private or shared, and from the river, as in the High Medieval France sketch. The sketch keeps that sketch's starting values: one public well per 200 to 400 people, and private wells in 10 to 30% of houses (estimate).
* A piped supply, called a conduit, brought spring water by gravity through lead pipes to public cisterns in the streets, where anyone could draw it free. London is the worked example. Its Great Conduit in Cheapside had been fed since the 1240s from springs at Tyburn, about 4 km to the west. By the 1450s the pipes also served a second conduit at the west end of Cheapside, one on Cornhill and one at the Standard in Cheapside, and springs at Paddington had been added to the supply. The mayor William Eastfield left money in 1438 for conduits in Fleet Street, at Aldermanbury and at Cripplegate, which his executors finished in the 1470s (Stow 1603; Magnusson 2001).
* The conduits' wardens took yearly fees from brewers, cooks and fishmongers, who used far more than a household. Private branch pipes were granted rarely. The flows were small: the sketch starts London's whole system at a few hundred cubic metres a day, perhaps 5 to 10 litres a head (estimate), so most water still came from wells and the Thames.
* Water-carriers sold river and conduit water by the load, as in the High Medieval France sketch.
* In other towns a conduit was usually the gift of a religious house or a bishop, which had built it for itself. Bishop Bekynton gave the town of Wells a supply from the cathedral's springs in 1451, with a conduit house in the market place. Exeter's city and cathedral shared pipes laid in vaulted passages under the streets. The reference town has wells and a stream, and a conduit only if a benefactor has given one.

### Cleaning and waste

* London's wards each had scavengers, householders who oversaw the paving and cleaning of the streets, and paid rakers, who carted refuse to laystalls outside the walls and to dung boats on the river (Sabine 1937).
* Houses had privies over cesspits, emptied at night by paid cleaners. The City's building rules required a cesspit to stand 2½ feet from a neighbour's land if it was lined with stone and 3½ feet if it was not (Chew and Kellaway 1973), and neighbours sued over leaking pits. There were public latrines on the bridge, over the Walbrook and the Fleet and on the river; the one that Richard Whittington paid for in Vintry ward, in use by 1421, had 128 seats, half for men and half for women, and was flushed by the tide (Sabine 1934).
* Butchers were made to slaughter and to dump offal away from the centre. Tanners, dyers and brewers fouled the streams they stood on.
* Towns did more of this than was once thought (Rawcliffe 2013), but wells near cesspits and churchyards were still fouled. The contamination parameters are those of the High Medieval France sketch, with London's rule on the distance of cesspits as a parameter of the town.

### Walls

* London's wall ran about 3.2 km around the landward side of about 130 ha, with seven gates and the gate on the bridge, and the Tower at its eastern end, outside the City's jurisdiction. The City's bounds took in the wards outside the gates as well, about 275 ha in all. The City kept the wall from tolls and levies, and in 1477, after the period, repaired a long stretch in brick made from clay dug just outside it (Stow 1603).
* The reference town is unwalled. About a hundred English towns ever had walls (Turner 1971), and a market town marked its bounds with a ditch and bars across the roads, if at all. On the continent nearly every town of the reference town's rank was walled, so the wall is a fact of the town.
* A wall has an upkeep in money, stone or brick, and labour for each metre each year, and a gate is a gateway with a toll, as in the High Medieval France sketch.

### Streets and paving

London's main streets were paved, and each householder was responsible for the paving in front of the house to the middle of the street, done by the City's paviours at the householder's cost. Smaller towns paved the market place and little else. The ruleset gives a paved street a lower travel time and lower contamination, and charges its upkeep to the frontagers or the town.

### Bridges

London Bridge is the worked example of a public work with its own endowment. It was a stone bridge of nineteen arches and a drawbridge, about 275 m long, carrying a chapel, two gates and about 140 houses and shops. The Bridge House, a trust under two wardens answerable to the City, kept it from the rents of the houses on it and of an estate of property across the City and beyond, given over two centuries by people who left land "to God and the bridge", and from tolls of about 2 pence on a cart crossing and 1 to 6 pence on a ship passing the drawbridge. Its rents were about £600 a year in 1461–62, and it kept a permanent staff of carpenters, masons and labourers and a store of stone, timber and elm piles (Harding and Wright 1995). A gate and the arches under it fell into the river in 1437, and the drawbridge was damaged in the fighting of July 1450. The trust rebuilt both, the first with the help of a levy by the City.

Elsewhere bridges were kept by a town, by a fraternity as at Abingdon, by a trust as at Rochester, or by the alms of travellers collected at a bridge chapel. A bridge is a street segment with a capacity and a toll, as in the High Medieval France sketch, and its holder may be an endowed trust.

### Quays, halls and fire

* A port's quays and cranes set the capacity of its gateway. London's were private, the City's or the Crown's, and each kind of good had its landing place and its sworn measurers and porters.
* Market halls, a guildhall, and the halls of the companies were built by the town or the bodies that used them.
* London had no fire service. Its rules, kept since the fire of 1212, required roofs of tile or stone, party walls of stone between houses, and, in each ward, hooks, ladders and ropes for pulling down burning houses, with a barrel of water before each door in summer. A town of thatch and timber, as the reference town largely is, burns more easily; the fire-risk parameters follow the roofing.

### Public health

English towns took no action against plague in this period beyond processions and the flight of those who could leave. Italian cities did. Ragusa had held incoming ships and travellers apart for a set term since 1377; Venice opened a permanent plague hospital on an island in 1423; and Milan, from about 1450, kept officers who recorded every death and could close gates, bar goods and isolate the sick (Cipolla 1976). The ruleset expresses quarantine as a rule that closes or delays a gateway to people and goods from a place where an epidemic is running, at a cost to trade.

## Demography and health

All figures here are estimates. England has no parish registers before 1538, and the measures below come from taxes, from the records of manors, and from communities of monks whose members' careers can be followed.

* Population. England had about 1.9 million people in 1450, against 4.75 million in 1290 and 2.5 million in 1377 (Broadberry et al. 2015); Hatcher (1977) allows somewhat more. It was lower in 1450 than in 1377, in spite of high wages and empty land, and did not grow until after 1500. The same was true of most of the region.
* Mortality. The best evidence is from monasteries. A monk of Christ Church, Canterbury, who had reached 20 could expect about 30 to 32 more years if he entered in the first half of the century and about 24 if he entered after 1445 (Hatcher 1986), and the monks of Westminster show the same fall (B. Harvey 1993). Monks were well fed and housed, so the cause was disease and not want. The sketch starts life expectancy at birth at 25 to 30 years, with 25 to 30% of children dying before their first birthday and 40 to 50% before 15, as in the High Medieval France sketch.
* Plague. The plague that arrived in 1348 returned for three centuries. In this period England had epidemics that were national or nearly so in 1434, 1438–39, 1457–59 and 1463–64, and London had outbreaks in more years than that (Hatcher 1977; Bean 1963; Gottfried 1978). Starting values, all estimates: a town is struck about once in 8 to 12 years, more often if it is a port or a capital; an outbreak runs for four to eight months and peaks in late summer and autumn; it kills 5 to 15% of the town's people, the young more than the old; villages are struck less often. An epidemic enters a town through its gateways, with people and goods from a place where it is running.
* When plague was in London the court, the lawyers and the rich left, and parliament was adjourned or moved, as it was from Westminster to Winchester in 1449. The ruleset expresses flight as households of the upper classes leaving for a term, taking their spending with them.
* Other disease: dysentery and fevers in late summer, respiratory disease in winter, as in the High Medieval France sketch. Leprosy was dying out. Ergotism was rarer, since less rye was eaten.
* Fertility and marriage. Women in English towns and in the villages of the south-east married in their early to middle twenties, after years in service, and a sizeable share never married (Goldberg 1992; Poos 1991). With mortality as it was, a total fertility of 4.5 to 5.5 children for a woman who married and lived to 45 barely replaced the population. In Mediterranean Europe marriage was earlier.
* Towns were deadlier than the country, by a premium of 10 to 30% as in the High Medieval France sketch, and kept their numbers only by migration.
* Famine. The dearth of 1437–40 was the last severe one of the century in England.
* Migration. People moved more than in 1300, since no lord could hold them and land and work were to be had anywhere. London drew apprentices and servants from all of England, the Midlands and the north as much as the home counties, and craftsmen from the Low Countries and Germany (see Statuses of person). The ruleset draws migrants from rural units as the High Medieval France sketch does, and from the outside world for a city that is a port.

For calibration, the ruleset should hold a rural population roughly level over decades, and a town's falling without migration.

## Numbers for plausibility and generation

* Density. London had perhaps 35,000 people on the 275 ha inside its bounds, the walled city and the wards outside the gates, about 130 a hectare, and perhaps 150 to 200 a hectare inside the wall (estimates from the figures above). Around 1300 the same ground held more than twice as many. The reference town holds 40 to 100 people a hectare, with gardens and empty plots among its houses (estimate).
* Rural density. A parameter of each rural unit. England averaged about 15 to 20 people per km²; the counties around London and East Anglia perhaps 25 to 40; Flanders, Holland and Lombardy more (estimates).
* Holdings. A household of 3.5 adult-male equivalents needs about 790 kg of wheat for bread and about 590 kg of barley for its ale. After seed and a tithe of one-tenth, a hectare of wheat leaves about 345 kg and a hectare of barley about 300 kg, so the household needs about 2.3 ha of wheat and 2 ha of barley, and with a third of the arable fallow about 6.5 ha in all. A yardland of 12 ha in three courses of 4 ha leaves about 590 kg of wheat and 610 kg of barley to sell, worth about 25s, against a rent of about 15s (all derived from the figures in this sketch). A yardland thus fed its household in bread and ale, which a holding of the same size in 1300 often had to feed two households on, and paid its rent from its grain. What money the husbandman had beyond that came from wool and stock, and the ones who prospered took a second and third holding.
* Sheep. A village's common might be stinted at 30 to 60 sheep for each yardland (estimate from Ault 1972). Thirty sheep give about 18 kg of wool a year, worth about 9s to 11s at £4 to £5 a sack.
* Plots. In London, frontages on the main streets were 3 to 6 m wide and plots 15 to 40 m deep, with a narrow alley leading to yards and smaller houses behind; a great house filled a plot 20 to 40 m wide round a courtyard (estimate from Schofield 1995 and Keene 1985a). In the reference town plots were 5 to 10 m wide, halves and thirds of the plots first laid out, and deep, with gardens.
* Streets. London's Cheapside was 15 to 20 m wide; other main streets 6 to 10 m; lanes 2 to 4 m (estimate). The reference town's market street widens to 15 to 25 m for the market.
* Buildings. In London, timber-framed houses of two or three storeys, and four on the best frontages, each storey jettied over the one below, with tiled roofs, cellars, and by this period brick chimneys in the better houses; stone for churches and the halls of great houses and companies (Schofield 1995). In the reference town, houses of one or two storeys with a hall open to the roof, of timber and wattle, thatched or tiled. Materials follow the region, as in the High Medieval France sketch.
* Households per building. In London one to three, with the poor in rows of one-room and two-room cottages built in alleys and yards; in the reference town, one.
* Parishes. London had over a hundred parish churches inside its bounds, one to every 300 to 400 people. A shrunken town had more churches than it could keep: Winchester, with 54 parish churches around 1300, kept about half of them by 1500 (Keene 1985b).
* Occupations. For the reference town, per 1,000 people: about 2 to 3 bakers, 3 to 4 butchers, 5 to 10 brewers and alehouses, 2 to 4 inns, 1 to 2 smiths, 4 to 6 shoemakers, 3 to 5 tailors, 3 to 6 building craftsmen, 2 to 4 mercers and drapers, and 3 to 6 priests (estimate). For London, the proportions of trades among new freemen in a town's register can be used until a better source is found (Swanson 1989).

## What the mechanisms must express

These are the candidate mechanisms the sketch implies. Most are the ones the High Medieval France sketch lists; they are named here as they are there, with what this ruleset adds to their parameters. The ones after them are not in that sketch. Each has a judgement of whether it looks general or specific. They are input to deriving the mechanism set, not decisions.

Shared with the High Medieval France sketch:

1. Calendar with movable feasts. The same mechanism, with an offset of nine days and the English terms.
2. Fast days and dietary substitution. The same.
3. Money of account. Units of pound, shilling, penny and mark.
4. Share of harvest in kind, taken at the field. The tithe only, at one-tenth. The mechanism also has to take a share of wool and young animals.
5. Fixed money due on a parcel. Rents of assize, customary rents, burgage rents and quit-rents. Adds a parameter the earlier period did not need: whether the holder may lower the due to fill a vacant holding, and by what rule.
6. Charge on a change of holder. Entry fines, heriots, reliefs and the licence for mortmain. Adds a charge in kind (the best animal), a trigger by the kind of buyer (a corporate body), and wardship, in which the lord takes the holding's revenue for the years of an heir's minority.
7. Monopoly facility with fee in kind. Suit of mill, little enforced. A parameter for the share of bound households that comply would cover it.
8. Labour levy. Watch and ward; labour services survive only as money.
9. Status of person with incidents. Adds the alien, with a poll tax, a higher customs rate and exclusions from retail and landholding; and the freeman of a town, a status conferred by a guild or by purchase that carries the right to retail and exemption from tolls. Whether noble status exempts from a levy is a parameter.
10. Apportioned lump-sum levy. The fifteenth and tenth, with fixed quotas for each community and a remission for decayed ones; London's levies by ward; the French taille.
11. Per-load toll at a point. Adds exemption by status, and a toll granted for a term and tied to a stated work.
12. Ad valorem tax on sales. Not used in England. Needed for the excises, aides and alcabala of the continent.
13. Farm of a revenue. The fee farm, held by a community for ever; leases of tithes and of the alnage.
14. Craft guild. Adds two ranks within the guild, the right of search over non-members, the conferring of a status, and property with endowed obligations.
15. Rente. Rent-charges, annuities for life and corrodies. A corrody is a rente paid in keep.
16. Lease and share tenancy. The demesne lease, with a parameter for stock supplied by the lessor; the mezzadria.
17. Market regulation. The assize of bread and ale, which sets a baker's and brewer's allowance and works as a licence fee; and a rule that a good, or a class of seller, must use a named market.
18. Dearth response. Adds a rule that opens or closes a gateway to a good when its price crosses a threshold.
19. Alms. The same, with more given by will.
20. Institutional household. Adds the almshouse, the college, the inn of court and the great household.
21. Carriage monopoly. Becomes a trade monopoly: a body whose members alone may take a good through a gateway, and to a named market, as the Staple did with wool. General in form if the Imperial Rome sketch's shippers' corporations are counted.
22. Jurisdictional patchwork. Precincts inside a city and suburbs outside it under other lords, where the city's rules on trade and crafts do not apply.
23. Military levy. The array and town contingents. Paid contract service needs no levy, only an occupation hired by a corporate actor for a term away from home.
24. Compulsory purchase. Purveyance; and the gabelle's compulsory purchase of salt, in which the actor sells rather than buys.
25. Requisition. The arrest of ships with their crews, and of carts, for the king's service at a set rate.
26. Common right. Adds a stint for each holding, and extinction of the right by enclosure.
27. Social class. Adds a legal cap on the goods a class may buy.
28. Itinerant household. The royal household, a parliament and the law terms: gatherings that arrive at a place for a season.
29. Foundation. Rare in the period. Needed for Pienza, for the Atlantic islands and for the resettlement of deserted land.
30. Grant of standing. Incorporation, county status and the reduction of a fee farm; revocation by the Crown.
31. Change of plot. Adds the reverse changes: merging plots, turning a plot to garden, letting a building decay, and throwing holdings together.

Not in the High Medieval France sketch:

32. Customs duty. A levy on a good crossing a gateway to or from the outside world, by weight, by piece or by value, at a rate that depends on the good, the direction and the merchant's status, with the revenue assignable to a stated expense. General (the Imperial Rome sketch's customs).
33. Public stockholding. A corporate actor keeps a stock of grain, bought at one price and released at another by its own rule. Parameters: capacity, funding, buying and release prices. General (in the Imperial Rome sketch).
34. Endowed trust. Property whose income is tied to a stated purpose: the upkeep of a bridge or conduit, an almshouse's places, a priest's wage. It is a corporate actor with a fixed spending rule, created by gift or bequest, and it cannot sell. Parameters: purpose, property, order of spending, what happens in deficit. Probably general (Rome's benefactions).
35. Bequest rule. When a household ends by death, its wealth is divided by rule among spouse, children and corporate actors. Parameters: the shares, which children inherit land, and the purposes that bequests go to. General.
36. Wage ceiling and compulsory service. A legal maximum wage for each occupation, by season and with or without food, and a rule that sends a household with neither land nor trade into yearly service. Parameters: the rates, the gap between law and practice, who can be compelled. Specific to this ruleset.
37. Rural industry by putting out. A merchant owns a material through several stages of work done for piece rates in other households, many of them in rural units, and sells the product through a city. Parameters: the stages, the piece rates, where the workers are. It requires rural units to have craft recipes as well as farming. Specific to this ruleset so far.
38. Land use of a rural unit. A unit's land is divided between arable and pasture, and the division can change: by its holders' choice as prices and labour change, or by enclosure. Parameters: the shares, labour needed for each use, the rule for conversion. General in form; the other sketches set the division as fixed.
39. Labour withheld. A household that has met the wants its class's ladder gives it offers fewer days of work. Parameters: the level of wants at which it stops. Possibly a parameter of the ladder of wants rather than a mechanism.
40. Sale on credit. A sale in which part of the price is paid at one or more later dates, with the debt held by the seller and enforceable against the buyer's goods. Parameters: the share paid down, the terms, default. Probably folded into a parameter of trade through a gateway.
41. Retaining fee. A regular payment from a household or corporate actor to other households for service at call. Probably a parameter of an actor's offices.
42. Epidemic by gateway. A disease that enters with people and goods from a place where it is running, with the flight of richer households and, in some towns, quarantine that closes or delays a gateway. Parameters: frequency, season, mortality by age, who flees, quarantine rules. General in form.
43. Droving. Carriage in which livestock walk to market with a drover, losing weight and needing pasture. A parameter of carriage for goods that are livestock. General.

## Sources

- Ault, Warren O. Open-Field Farming in Medieval England: A Study of Village By-Laws. London: Allen and Unwin, 1972.
- Bailey, Mark. The Decline of Serfdom in Late Medieval England: From Bondage to Freedom. Woodbridge: Boydell, 2014.
- Barron, Caroline M. "The Parish Fraternities of Medieval London." In The Church in Pre-Reformation Society, edited by Caroline M. Barron and Christopher Harper-Bill, 13–37. Woodbridge: Boydell, 1985.
- Barron, Caroline M. "Centres of Conspicuous Consumption: The Aristocratic Town House in London 1200–1550." London Journal 20, no. 1 (1995): 1–16.
- Barron, Caroline M. London in the Later Middle Ages: Government and People 1200–1500. Oxford: Oxford University Press, 2004.
- Bean, J. M. W. "Plague, Population and Economic Decline in England in the Later Middle Ages." Economic History Review 15, no. 3 (1963): 423–437.
- Bennett, Judith M. Ale, Beer, and Brewsters in England: Women's Work in a Changing World, 1300–1600. Oxford: Oxford University Press, 1996.
- Beresford, Maurice. The Lost Villages of England. London: Lutterworth Press, 1954.
- Bois, Guy. Crise du féodalisme: économie rurale et démographie en Normandie orientale du début du 14e siècle au milieu du 16e siècle. Paris: Presses de la Fondation nationale des sciences politiques, 1976.
- Bolton, J. L., ed. The Alien Communities of London in the Fifteenth Century: The Subsidy Rolls of 1440 and 1483–4. Stamford: Paul Watkins, 1998.
- Bradley, Helen, ed. The Views of the Hosts of Alien Merchants, 1440–1444. London Record Society 46. London, 2012.
- Brayson, Alex. "The Fiscal Constitution of Later Medieval England: The Reign of Henry VI." PhD thesis, University of York, 2013.
- Bridbury, A. R. England and the Salt Trade in the Later Middle Ages. Oxford: Clarendon Press, 1955.
- Broadberry, Stephen, Bruce M. S. Campbell, Alexander Klein, Mark Overton and Bas van Leeuwen. British Economic Growth, 1270–1870. Cambridge: Cambridge University Press, 2015.
- Campbell, Bruce M. S. English Seigniorial Agriculture, 1250–1450. Cambridge: Cambridge University Press, 2000.
- Campbell, Bruce M. S., James A. Galloway, Derek Keene and Margaret Murphy. A Medieval Capital and its Grain Supply: Agrarian Production and Distribution in the London Region c. 1300. Historical Geography Research Series 30, 1993.
- Campbell, Bruce M. S., and Cormac Ó Gráda. "Harvest Shortfalls, Grain Prices, and Famines in Preindustrial England." Journal of Economic History 71, no. 4 (2011): 859–886.
- Carlin, Martha. Medieval Southwark. London: Hambledon Press, 1996.
- Carus-Wilson, E. M. "Evidences of Industrial Growth on Some Fifteenth-Century Manors." Economic History Review 12, no. 2 (1959): 190–205.
- Carus-Wilson, E. M. "The First Half-Century of the Borough of Stratford-upon-Avon." Economic History Review 18, no. 1 (1965): 46–63.
- Carus-Wilson, E. M., and Olive Coleman. England's Export Trade, 1275–1547. Oxford: Clarendon Press, 1963.
- Chew, Helena M., and William Kellaway, eds. London Assize of Nuisance, 1301–1431: A Calendar. London Record Society 10. London, 1973.
- Cipolla, Carlo M. Public Health and the Medical Profession in the Renaissance. Cambridge: Cambridge University Press, 1976.
- Clark, Gregory. "The Price History of English Agriculture, 1209–1914." Research in Economic History 22 (2004): 41–123.
- Contamine, Philippe. Guerre, État et société à la fin du Moyen Âge: études sur les armées des rois de France, 1337–1494. Paris: Mouton, 1972.
- Davis, James. Medieval Market Morality: Life, Law and Ethics in the English Marketplace, 1200–1500. Cambridge: Cambridge University Press, 2012.
- Davis, Norman, ed. Paston Letters and Papers of the Fifteenth Century. 2 vols. Oxford: Clarendon Press, 1971–1976.
- Day, John. "The Great Bullion Famine of the Fifteenth Century." Past and Present 79 (1978): 3–54.
- Dobson, R. B. "Urban Decline in Late Medieval England." Transactions of the Royal Historical Society, 5th series, 27 (1977): 1–22.
- Dollinger, Philippe. The German Hansa. Translated by D. S. Ault and S. H. Steinberg. London: Macmillan, 1970.
- Du Boulay, F. R. H. "Who Were Farming the English Demesnes at the End of the Middle Ages?" Economic History Review 17, no. 3 (1965): 443–455.
- Dyer, Christopher. "A Redistribution of Incomes in Fifteenth-Century England?" Past and Present 39 (1968): 11–33.
- Dyer, Christopher. "Changes in Diet in the Late Middle Ages: The Case of Harvest Workers." Agricultural History Review 36, no. 1 (1988): 21–37.
- Dyer, Christopher. Standards of Living in the Later Middle Ages: Social Change in England c. 1200–1520. Cambridge: Cambridge University Press, 1989.
- Dyer, Christopher. An Age of Transition? Economy and Society in England in the Later Middle Ages. Oxford: Oxford University Press, 2005.
- Farmer, David L. "Prices and Wages, 1350–1500." In The Agrarian History of England and Wales, vol. 3, 1348–1500, edited by Edward Miller, 431–525. Cambridge: Cambridge University Press, 1991.
- Fortescue, Sir John. De laudibus legum Angliae, c. 1470. Edited and translated by S. B. Chrimes. Cambridge: Cambridge University Press, 1942.
- Fortescue, Sir John. The Governance of England, c. 1471–1476. Edited by Charles Plummer. Oxford: Clarendon Press, 1885.
- Fourquin, Guy. Les campagnes de la région parisienne à la fin du Moyen Âge, du milieu du XIIIe siècle au début du XVIe siècle. Paris: Presses universitaires de France, 1964.
- Galloway, James A. "London's Grain Supply: Changes in Production, Distribution and Consumption during the Fourteenth Century." Franco-British Studies 20 (1995): 23–34.
- Galloway, James A., Derek Keene and Margaret Murphy. "Fuelling the City: Production and Distribution of Firewood and Fuel in London's Region, 1290–1400." Economic History Review 49, no. 3 (1996): 447–472.
- Goldberg, P. J. P. Women, Work, and Life Cycle in a Medieval Economy: Women in York and Yorkshire c. 1300–1520. Oxford: Clarendon Press, 1992.
- Gottfried, Robert S. Epidemic Disease in Fifteenth-Century England: The Medical Response and the Demographic Consequences. New Brunswick: Rutgers University Press, 1978.
- Gray, H. L. "Incomes from Land in England in 1436." English Historical Review 49, no. 196 (1934): 607–639.
- Grummitt, David. "William, Lord Hastings, the Calais Garrison and the Politics of Yorkist England." The Ricardian 12, no. 153 (2001): 262–274.
- Hanham, Alison. The Celys and Their World: An English Merchant Family of the Fifteenth Century. Cambridge: Cambridge University Press, 1985.
- Harding, Vanessa, and Laura Wright, eds. London Bridge: Selected Accounts and Deeds, 1381–1538. London Record Society 31. London, 1995.
- Harvey, Barbara. "Work and Festa Ferianda in Medieval England." Journal of Ecclesiastical History 23, no. 4 (1972): 289–308.
- Harvey, Barbara. Living and Dying in England, 1100–1540: The Monastic Experience. Oxford: Clarendon Press, 1993.
- Harvey, I. M. W. Jack Cade's Rebellion of 1450. Oxford: Clarendon Press, 1991.
- Hatcher, John. English Tin Production and Trade before 1550. Oxford: Clarendon Press, 1973.
- Hatcher, John. Plague, Population and the English Economy, 1348–1530. London: Macmillan, 1977.
- Hatcher, John. "Mortality in the Fifteenth Century: Some New Evidence." Economic History Review 39, no. 1 (1986): 19–38.
- Hatcher, John. "The Great Slump of the Mid-Fifteenth Century." In Progress and Problems in Medieval England: Essays in Honour of Edward Miller, edited by Richard Britnell and John Hatcher, 237–272. Cambridge: Cambridge University Press, 1996.
- Hatcher, John. "Labour, Leisure and Economic Thought before the Nineteenth Century." Past and Present 160 (1998): 64–115.
- Herlihy, David, and Christiane Klapisch-Zuber. Tuscans and Their Families: A Study of the Florentine Catasto of 1427. New Haven: Yale University Press, 1985.
- James, Margery Kirkbride. Studies in the Medieval Wine Trade. Edited by Elspeth M. Veale. Oxford: Clarendon Press, 1971.
- Keene, Derek. Cheapside before the Great Fire. London: Economic and Social Research Council, 1985. (Keene 1985a.)
- Keene, Derek. Survey of Medieval Winchester. Winchester Studies 2. Oxford: Clarendon Press, 1985. (Keene 1985b.)
- Klein, Julius. The Mesta: A Study in Spanish Economic History, 1273–1836. Cambridge, Mass.: Harvard University Press, 1920.
- Langdon, John. Horses, Oxen and Technological Innovation: The Use of Draught Animals in English Farming from 1066 to 1500. Cambridge: Cambridge University Press, 1986.
- Langdon, John. Mills in the Medieval Economy: England 1300–1540. Oxford: Oxford University Press, 2004.
- Letters, Samantha. Gazetteer of Markets and Fairs in England and Wales to 1516. 2 vols. List and Index Society, Special Series 32–33. Kew: List and Index Society, 2003.
- Lloyd, T. H. The English Wool Trade in the Middle Ages. Cambridge: Cambridge University Press, 1977.
- Lloyd, T. H. England and the German Hanse, 1157–1611: A Study of their Trade and Commercial Diplomacy. Cambridge: Cambridge University Press, 1991.
- Mack, Charles R. Pienza: The Creation of a Renaissance City. Ithaca: Cornell University Press, 1987.
- Magnusson, Roberta J. Water Technology in the Middle Ages: Cities, Monasteries, and Waterworks after the Roman Empire. Baltimore: Johns Hopkins University Press, 2001.
- Mallett, Michael. Mercenaries and their Masters: Warfare in Renaissance Italy. London: Bodley Head, 1974.
- Masschaele, James. "Transport Costs in Medieval England." Economic History Review 46, no. 2 (1993): 266–279.
- McFarlane, K. B. The Nobility of Later Medieval England. Oxford: Clarendon Press, 1973.
- Munro, John H. "Wool-Price Schedules and the Qualities of English Wools in the Later Middle Ages c. 1270–1499." Textile History 9 (1978): 118–169.
- Munro, John H. "Builders' Wages in Southern England and the Southern Low Countries, 1346–1500: A Comparative Study of Trends in and Levels of Real Incomes." In L'edilizia prima della rivoluzione industriale, secc. XIII–XVIII, edited by Simonetta Cavaciocchi, 1013–1076. Florence: Le Monnier, 2005.
- Nightingale, Pamela. A Medieval Mercantile Community: The Grocers' Company and the Politics and Trade of London, 1000–1485. New Haven: Yale University Press, 1995.
- Origo, Iris. "The Domestic Enemy: The Eastern Slaves in Tuscany in the Fourteenth and Fifteenth Centuries." Speculum 30, no. 3 (1955): 321–366.
- Ormrod, W. Mark, Bart Lambert and Jonathan Mackman. Immigrant England, 1300–1550. Manchester: Manchester University Press, 2019.
- Phelps Brown, E. H., and Sheila V. Hopkins. "Seven Centuries of Building Wages." Economica 22, no. 87 (1955): 195–206.
- Poos, L. R. A Rural Society after the Black Death: Essex 1350–1525. Cambridge: Cambridge University Press, 1991.
- Rappaport, Steve. Worlds within Worlds: Structures of Life in Sixteenth-Century London. Cambridge: Cambridge University Press, 1989.
- Rawcliffe, Carole. Urban Bodies: Communal Health in Late Medieval English Towns and Cities. Woodbridge: Boydell, 2013.
- Rosser, Gervase. Medieval Westminster, 1200–1540. Oxford: Clarendon Press, 1989.
- Rous, John. Historia Regum Angliae, c. 1486. Edited by Thomas Hearne. Oxford, 1716.
- Ruddock, Alwyn A. Italian Merchants and Shipping in Southampton, 1270–1600. Southampton: University College, 1951.
- Sabine, Ernest L. "Latrines and Cesspools of Mediaeval London." Speculum 9, no. 3 (1934): 303–321.
- Sabine, Ernest L. "City Cleaning in Mediaeval London." Speculum 12, no. 1 (1937): 19–43.
- Schofield, John. Medieval London Houses. New Haven: Yale University Press, 1995.
- Smith, Terence Paul. The Medieval Brickmaking Industry in England, 1400–1450. British Archaeological Reports, British Series 138. Oxford, 1985.
- Spufford, Peter. Handbook of Medieval Exchange. London: Royal Historical Society, 1986.
- Spufford, Peter. Money and its Use in Medieval Europe. Cambridge: Cambridge University Press, 1988.
- Statutes of the Realm, vol. 2. London: Record Commission, 1816. The statutes cited by regnal year and chapter are printed there.
- Stephenson, M. J. "Wool Yields in the Medieval Economy." Economic History Review 41, no. 3 (1988): 368–391.
- Stow, John. A Survey of London, 1603. Edited by Charles Lethbridge Kingsford. 2 vols. Oxford: Clarendon Press, 1908.
- Sutton, Anne F. The Mercery of London: Trade, Goods and People, 1130–1578. Aldershot: Ashgate, 2005.
- Swanson, Heather. Medieval Artisans: An Urban Class in Late Medieval England. Oxford: Blackwell, 1989.
- Thomson, J. A. F. "Tithe Disputes in Later Medieval London." English Historical Review 78, no. 306 (1963): 1–17.
- Thrupp, Sylvia L. The Merchant Class of Medieval London, 1300–1500. Chicago: University of Chicago Press, 1948.
- Turner, Hilary L. Town Defences in England and Wales: An Architectural and Documentary Study, AD 900–1500. London: John Baker, 1971.
- Unger, Richard W. Beer in the Middle Ages and the Renaissance. Philadelphia: University of Pennsylvania Press, 2004.
- Unwin, George. The Gilds and Companies of London. London: Methuen, 1908.
- Veale, Elspeth M. The English Fur Trade in the Later Middle Ages. Oxford: Clarendon Press, 1966.
- Weinbaum, Martin. The Incorporation of Boroughs. Manchester: Manchester University Press, 1937.
- Wolfe, Martin. The Fiscal System of Renaissance France. New Haven: Yale University Press, 1972.
- Woolgar, C. M. The Great Household in Late Medieval England. New Haven: Yale University Press, 1999.
