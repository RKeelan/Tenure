# Tokugawa Japan: ruleset sketch

This is the untuned sketch of the Tokugawa Japan ruleset. It states, in the simulation's terms, what the ruleset has to express about food supply, labour, tenure, taxation, and who laid out settlements and how they grew, so that the mechanism set can be derived from it and from the other ruleset sketches together (see "Rulesets" in the [design](../Design.md)). Numbers are starting values with ranges and sources, not calibrated values. Where a figure is an estimate rather than a reported one, the text says so and says how it was made. Where evidence from the 1660s to the 1690s is missing and evidence from the eighteenth century is borrowed, the text says that too.

The ruleset is the latest of the pre-modern periods among the sketches, and the furthest from the [Imperial Rome](imperial-rome.md), [High Medieval France](high-medieval-france.md) and [Late Medieval England](late-medieval-england.md) sketches in its institutions. Where it shares a mechanism with them, this sketch names the mechanism and gives only what differs. Most of its length goes to what they lack: land and incomes measured in rice, a tax paid by the village as a body, a ruling class paid in a grain it had to sell, a national market in that grain, three moneys at floating rates, towns zoned by legal status, and lords who had to keep a second household in a distant capital.

Japanese terms are given in italics at first use, in the Hepburn romanisation, and personal names are given family name first.

## Scope

### Period

The ruleset covers 1661 to 1695, from the first year of the Kanbun era to the Genroku recoinage, and is calibrated on Osaka and the Kinai around 1690.

* The period has one coinage. The gold and silver coins first struck in 1601 kept their weight and fineness until the bakufu, the shogun's government, debased both in 1695 (see Money).
* The institutions the sketch has to place were complete and no longer changing. Alternate attendance had bound all the lords since 1642, foreign trade had been confined to four gateways since 1641, and the cadastral surveys that measured every village in rice had been carried through. Within the period itself the religious registers became annual and universal (1664 to 1671), a single measure for rice was imposed (1669), the two shipping circuits that brought the tax rice of the north to Edo and Osaka were opened (1671 and 1672), and the bakufu resurveyed its own land in the Kinai (1677 to 1679).
* It begins after the Meireki fire of March 1657, which destroyed most of Edo. The rebuilt city, with its firebreaks, widened streets and standing fire brigades, is the one the ruleset describes.
* The sources are dense and many are in print. Osaka's population was counted from 1665. Village population registers survive in series from the 1670s (Hayami 1973). The town records of Kanazawa have a modern study that ends in 1700 (McClain 1982). Ihara Saikaku's stories of merchant life appeared from 1688, Miyazaki Yasusada's farming manual *Nōgyō zensho* in 1697, and Engelbert Kaempfer, physician to the Dutch at Nagasaki, twice travelled the highway to Edo in 1691 and 1692 and described what he saw (Kaempfer 1999).
* It ends before the recoinages of 1695 to 1714, which changed every price, and before the reforms of the Kyōhō era (1716 to 1736), which licensed merchant associations as a matter of policy, fixed the land tax for terms of years, recognised futures trading in rice at Osaka (1730) and counted the population of the whole country for the first time (1721).

Several institutions that this sketch needs are better documented just after the period than within it, among them the Dōjima rice exchange, the licensed associations and the town fire brigades of Edo. Where the sketch draws on the later evidence it says so, and it describes the institution in the form it had before 1695.

The seventeenth century was a century of growth. Between 1600 and 1720 the population roughly doubled, the arable grew by about two-fifths, and the three great cities and some two hundred castle towns were built almost from nothing (Hayami and Miyamoto 1988; Rozman 1973). By the 1690s the growth was reaching its limits: accessible forests had been cut, new fields were being pushed onto riverbeds and hillsides, and villages were in court with each other over water and grass (Totman 1989; Totman 1993). The ruleset's defaults describe a country that is filling up: holdings small and intensively worked, wages modest, cities at or near their greatest size for a century to come.

### Region and scales

The ruleset's scope is the Japan of the Tokugawa settlement, from southern Kyushu to the northern end of Honshu: the lands held by the shogun and by about 250 lords, the *daimyō*, each with a domain assessed at 10,000 *koku* of rice or more. Its goods, economy, tenures, levies and obligations are general systems with parameters, and regional forms are variants of them. The islands to the north and south, Ezo and the Ryukyu kingdom, lie in the outside world.

Its calibration region is the Kinai, the five provinces around Kyoto and Osaka (Yamashiro, Yamato, Kawachi, Izumi and Settsu), with the neighbouring parts of Ōmi and Harima. It was the most commercial farming country in Japan, growing cotton and rapeseed for sale on fields manured with bought fertiliser, and it was the least consolidated politically: the bakufu's own land lay intermixed with small domains, the fiefs of the shogun's bannermen, and the estates of the court and the great temples, so that one village often had several lords. The starting values come from there, and its institutions are the worked examples.

The kinds of place the ruleset covers, each with an example:

- a great city (the "three capitals"): Edo, the shogun's seat, at about a million people; Osaka, the market for the country's rice and goods, at about 350,000; and Kyoto, the seat of the emperor and of the finest crafts, at 350,000 to 400,000. Each was ruled directly by the bakufu through magistrates;
- a great castle town of 50,000 to 120,000, the seat of one of the largest domains: Kanazawa, Nagoya, Sendai, Hiroshima and Okayama;
- a castle town (*jōkamachi*) of 3,000 to 20,000, the seat of an ordinary domain, the reference town below;
- a port or town under a bakufu magistrate: Nagasaki, the gateway for Chinese and Dutch trade, Sakai, Fushimi and Nara;
- a post town (*shukuba*) on one of the highways, of a few hundred to a few thousand people, bound to supply men and horses to official travellers (see Alternate attendance);
- a country town (*zaigōmachi*) of 1,000 to 10,000, grown on a market, a temple or a rural industry, and in law a village: Hirano, Tondabayashi and Imai in the Kinai, and the sake-brewing towns of Itami and Ikeda;
- a village (*mura*) of 30 to 150 households, the unit that held land, paid tax and kept its own registers.

Whether a town has a castle, a magistrate, a post station, a market or a licensed quarter is a fact about that town, set in its scenario, not a default of the ruleset. The ruleset is exercised at three scales.

* The reference town is one worked combination: the castle town of a domain of about 50,000 koku in the Kinai or on its edge, with 5,000 to 8,000 people. It has a castle within moats, held by a lord who is one of the shogun's hereditary vassals; about 300 to 500 retainers of samurai rank and as many foot soldiers and attendants, who with their families and servants are nearly half of the town; ten to twenty townsmen's wards along the highway that the lord has led through the town; a row of temples on its edge; a rice granary and the offices of the domain; and a hinterland of 100 to 130 villages that pay their tax to it. Takatsuki in Settsu, Kishiwada in Izumi and Akō in Harima are examples of the type, but the reference town is generic and borrows no specific facts from them (the sizes are estimates, made from the rule of thumb that a castle town held about a tenth as many people as its domain had koku; see Numbers for plausibility and generation).
* The worked castle town is Kanazawa, the seat of the Maeda house of Kaga, whose domain of about a million koku was the largest in the country after the shogun's. It is not in the Kinai and it is far larger than the reference town, at about 100,000 to 120,000 people (see Demography and health). It is chosen for its records. The Maeda administration kept and has had published its town ordinances, magistrates' records and population counts; McClain (1982) follows the town from its founding in 1583 to 1700, which is this sketch's period; and Brown (1993) does the same for the domain's surveys and villages. No small castle town of the Kinai has a study of that depth in a western language. Kanazawa is also tied to the calibration region by the mechanism the sketch most needs to express: Kaga was among the largest senders of tax rice to Osaka, and lived on what it fetched there. Where Kanazawa's proportions are used for the reference town, the text says so.
* The large city is Osaka, at about 330,000 people in 1689 and 360,000 in 1699 (see Demography and health), between the design's ceiling and its supported maximum. It is the example for the rice market, the domain warehouses, the money-changers, the wholesalers and the ward. Edo, at about a million, is the supported maximum, and is the example for the lords' compounds, for fire and for a piped water supply.

Each section below gives the general form first, with the reference town, Kanazawa and Osaka as worked examples, and marks what applies only to a great city.

### Calendar

The ruleset's dates are historical dates expressed in the modern (Gregorian) calendar, with 24 equal hours a day and the year beginning on 1 January. Simulated years are years of the period. The period's own calendar cannot be converted by adding a fixed number of days, as the Julian calendar of the other sketches can, because it followed the moon.

* A month began on the day of the new moon and had 29 or 30 days. Twelve months made a year of 354 or 355 days, and seven years in every nineteen had a thirteenth, intercalary month, inserted wherever the reckoning required it and numbered as a repeat of the month before.
* New Year's Day therefore fell on a different modern date each year, between about 21 January and 20 February. Every date in the year moved with it, by up to a month from one year to the next against the sun.
* The calendar in use to the end of 1684 was the *Senmyō* calendar, a Chinese reckoning adopted in 862. From 1685 it was the *Jōkyō* calendar, computed by Shibukawa Shunkai, the first made in Japan. The change corrected an accumulated error of two days and did not alter the calendar's structure.

So the ruleset carries the calendar as data: for each year of the period, the modern date of the first day of each month, and which month, if any, is intercalary, taken from the standard conversion tables (Tsuchihashi 1952). Every feast, term and due date is given as a month and a day of the period's calendar and converted through that table, as Easter is computed in the other sketches. Almost everything on this calendar is movable in modern dates. A run longer than the table has to repeat it or compute the calendar; the cycle of intercalary months nearly repeats every nineteen years.

The farming year followed the sun, not the months. The calendar marked 24 solar terms, each about fifteen days long and falling within a day of the same modern date every year, and printed almanacs added the days farmers watched for: the eighty-eighth night after the start of spring, about 2 May, the end of frosts and the time to sow cotton and prepare seedbeds, and the two-hundred-and-tenth day, about 1 September, when typhoons threatened the rice in flower. The ruleset gives farm work in modern dates. In the Kinai:

- Rice seedbeds sown in late April and early May.
- Winter barley, wheat and rapeseed harvested from mid May to early June.
- Rice transplanted from early June to early July, in the rains, on double-cropped land as soon as the winter crop is off and the field flooded and ploughed.
- Cotton sown in early to mid May and picked from late August to October.
- Weeding and watering through July and August, the months of heaviest labour and of disputes over irrigation water.
- Typhoons from late August to early October.
- Rice harvested from late September to early November, then dried, threshed and hulled.
- Winter crops sown on the drained paddies in November.
- Tax rice delivered to the lord's granary between November and January, and shipped to Osaka from late autumn to the following summer.
- The hunger gap in late spring and early summer, before the barley is cut. The price of rice is lowest after the harvest and highest in summer.

In the north and in the mountains there was one crop a year, transplanted in late May and June and cut in October, and the snow closed the roads and the Sea of Japan from November to March.

Days of rest. There was no week and no weekly day of rest.

- Townsmen's shops and workshops commonly closed on the first and the fifteenth of each month, at the New Year for three days or more, at the Bon festival of the dead in the middle of the seventh month, and on the five seasonal festivals (*sekku*): the seventh of the first month, the third of the third, the fifth of the fifth, the seventh of the seventh and the ninth of the ninth. That is about 35 to 40 days a year, which leaves about 315 to 320 on which work is allowed, some forty more than in the European sketches (estimate, from the list). This is the calendar's rule; how many of those days anyone works is a result of the simulation (see Working hours).
- Servants and apprentices had two holidays a year on which they could go home, the sixteenth of the first month and the sixteenth of the seventh.
- A village fixed its own rest days by agreement, for its shrine festival, for the end of transplanting and the end of harvest, and declared extra ones for rain after drought. They numbered perhaps 20 to 30 a year in this period and more later (estimate).

No days changed what people ate in the way that Lent and the Friday fast did. Households avoided fish on the anniversaries of their dead, and ate rice cakes of glutinous rice at the New Year, and the ruleset gives neither a mechanism. Meat of four-footed animals was little eaten at any time (see Consumption per head).

Payment terms:

- Debts between merchants, and shop credit to households, were settled twice a year, on the eve of Bon and on the last day of the year, and in some trades at the seasonal festivals as well. The last night of the year, on which every account had to be closed, is the subject of a whole book of Saikaku's stories (Saikaku 1692).
- House rents were paid by the month, so a year with an intercalary month had thirteen rents.
- Servants hired by the year changed places on one day, the fifth of the third month, fixed for Edo in 1668 and for the whole country in 1672; those hired by the half-year changed again in the ninth month.
- A village's tax bill came in the autumn and was paid in instalments by the end of the twelfth month.
- Stipends of rice were paid out after the harvest, with advances in spring and summer (see The stipend).
- Lords changed places between Edo and their domains in set months (see Alternate attendance).

Markets and shipping:

- Country markets met six times a month, on the days of the month ending in a fixed pair of digits, such as the second and seventh or the fourth and ninth, so every five days. Neighbouring markets took different pairs. Great cities had daily markets.
- Shipping was seasonal. The north-west winds closed the Sea of Japan in winter, so ships from the north reached Osaka between late spring and autumn. Between Osaka and Edo ships sailed all year, with losses highest in the typhoon months and in winter.

Reading sources:

- Years are named by era and counted within it: Kanbun (1661 to 1673), Enpō (1673 to 1681), Tenna (1681 to 1684), Jōkyō (1684 to 1688) and Genroku (1688 to 1704). An era could change in mid-year. Years also carry one of sixty names from a cycle of ten "stems" and twelve animals.
- A date is an era year, a month number and a day. The first month began in late January or February, so month numbers run three to seven weeks behind modern ones, and the twelfth month of a Japanese year falls mostly in January of the next modern year. Dates of historical events in this sketch are converted to modern dates unless the month is given by number.
- Ages in the registers are counted from one at birth and raised by one at each New Year, so they run one to two years above age in completed years.
- The day was divided into twelve hours, six from dawn to dusk and six from dusk to dawn, so a daytime hour was longer in summer than in winter. They were told by temple and castle bells.

### Money

Japan had three moneys, one in each metal, and no fixed rate between them.

* Gold was counted. The unit was the *ryō*, struck as an oval coin, the *koban*, and divided into four *bu*, each of four *shu*. Gold was the money of account of Edo and the east, and of the bakufu's own accounts.
* Silver was weighed. It circulated as cast slabs and small lumps of no fixed size, of a fineness of 80%, which were weighed at each payment or passed in sealed packets made up by a money-changer. The unit was a weight, the *monme* of about 3.75 g, with 1,000 monme to the *kan* (or *kanme*). Silver was the money of account of Osaka, Kyoto and the west.
* Copper was counted. The coin was the *mon*, cast in great numbers since 1636, and strung in hundreds and thousands, 1,000 mon making a *kanmon*. It was the money of small payments everywhere: retail prices, day wages, fares and inn charges.

The bakufu declared in 1609 that one ryō was 50 monme of silver and 4,000 mon. The market paid no attention. Rates were made each day by the money-changers of Osaka and Edo, and through the period gold stood near 60 monme to the ryō, a little over 61 on the eve of the recoinage (Suzuki 2023); the bakufu recognised the market by resetting its own rate to 60 monme in 1700. No series for copper in the period was found. A quotation of 1657 puts a thousand mon at 18 monme, which is about 3,300 mon to the ryō, so copper was at times dearer than the official rate. The rate between gold and silver was in effect an exchange rate between Edo and Osaka. Because Edo bought its goods in Osaka, and the lords sold their rice in Osaka and spent the proceeds in Edo, the two flows could be set off against each other by bills of exchange, and the money-changers who did so were the country's bankers (see The Osaka rice market).

The ruleset's money of account is silver, in the coinage of 1601 to 1695, since silver was what the calibration region reckoned in. Every price, wage, rent and levy in the ruleset is in that money. The simulation holds all money as a whole number of the ruleset's base unit, one thousandth of a monme: a monme is 1,000 units and a kan 1,000,000. Prices are held finer than the base unit, in fixed point. The simulation does not model coins, the weighing of silver or the changing of one metal for another.

Figures that sources give in gold or copper are converted at fixed starting rates of 60 monme to the ryō and 4,000 mon to the ryō, so a ryō is 60,000 units, a bu 15,000, and a mon 15. That makes the base unit finer than the smallest coin. A labourer's day at 1 monme is 1,000 units.

Fixing the rates is a stylisation with a cost, which the mechanism set should weigh (see What the mechanisms must express). A household paid in copper and a merchant holding silver were on different sides of a rate that moved, and a lord's income in Osaka silver bought more or less in Edo gold from one year to the next. A scenario can approximate the second by moving the prices at which the outside world buys and sells; the first is lost.

Two things that were not money did much of money's work, and the ruleset has to hold both.

* Rice. The land tax was assessed and largely paid in rice, the ruling class was paid in rice, servants and soldiers were partly paid in rice, and a holding, a village, a domain and a man's rank were all stated as a number of koku. Rice is a good in the simulation, not a money. But a levy, a wage and a rent must each be payable in a good, and the ruleset needs an assessment in koku, the *kokudaka*, attached to land and to the actors that hold it, as the base on which levies and obligations are reckoned (see The kokudaka).
* Paper. Osaka merchants paid each other by drawing on their accounts with money-changers, and bills on a domain's rice passed from hand to hand (see The Osaka rice market). From 1661, when Fukui did so first, domains issued paper notes (*hansatsu*) for use within their borders, redeemable in silver, and forced them on their people in place of coin. The simulation's money of account already stands for balances rather than coins, so merchants' paper needs nothing. A domain's notes are a different matter, a money that an actor inside the simulation creates, and the sketch treats them as a forced loan from the domain's people (see Corporate actors and their offices).

For reading sources: the large gold piece called the *ōban* was a gift and not a coin of commerce; strings of copper were customarily four short in the hundred, 96 coins passing as 100; and the Chinese and Dutch at Nagasaki kept their accounts in the tael, which was ten monme.

For comparison with the other sketches by silver content, a monme of this coinage held about 3.0 g of pure silver, a little more than three English pennies of 1412 to 1464. Prices cannot be compared across the two through silver, since American and Japanese mines had changed its value in between.

### Units of measure

Measures were set by the bakufu and the domains and were more uniform than in medieval Europe, though the rod used to survey land and the size of the rice bale differed from one domain to the next. The ruleset stores and states every quantity in SI units, and uses the values below to convert figures from sources.

- Capacity: 1 koku = 10 *to* = 100 *shō* = 1,000 *gō*. The shō of the Kyoto measure, which the bakufu made the only lawful one in 1669, is 1.804 litres, so a koku is about 180.4 litres.
- Rice by weight: a koku of hulled, unpolished rice (brown rice, the form in which tax was paid and yields were assessed) weighs about 150 kg, with a range of 140 to 155. A koku of rice in the husk weighs about 105 kg, and by the surveyors' convention hulls to half a koku of brown rice. Polishing brown rice to white removes about a tenth of its weight (estimates from modern bulk densities and milling rates).
- Other grains: a koku of barley weighs about 110 to 125 kg, and of soybeans about 135 kg (estimates from modern bulk densities).
- The bale (*hyō*), the straw sack in which rice was stored, shipped and paid out, held 3.5 to in the bakufu's stipends (about 52 kg), 4 to in much of the west (about 60 kg) and 5 to in Kaga (about 75 kg). A ship's size was given in the koku of rice it could carry: a "thousand-koku ship" carried about 150 tonnes.
- Weight: the monme, about 3.75 g; the *kin* of 160 monme, about 600 g; the kan of 1,000 monme, about 3.75 kg. The Nagasaki trade reckoned in piculs of 100 kin, about 60 kg.
- Length: the *shaku*, 0.303 m; the *ken* of 6 shaku, 1.818 m, in Edo and the east, and of 6.5 shaku, 1.970 m, in Kyoto, Osaka and the west, where it was the module of buildings and house lots; the *chō* of 60 ken, about 109 m; the *ri* of 36 chō, about 3.93 km.
- Area: the *bu* or *tsubo*, one ken square, about 3.3 m²; the *tan* of 300 bu, about 0.099 ha; the *chō* of 10 tan, about 0.99 ha. Land surveys used rods of their own, of 6.3 shaku under Hideyoshi and 6.1 shaku under the Tokugawa, so a tan in a land register is between 0.10 and 0.11 ha before any error of the survey, and the surveys were neither accurate nor kept up (Brown 1987). The sketch takes a tan as 0.1 ha and a chō as 1 ha.
- Cloth: the bolt (also *tan*), enough for one adult's robe, about 0.34 m wide and 10.6 m long, roughly 3.6 m².

The ruleset's units for each good are given in the next section.

## Goods

The simulation tracks a good only if a household, an establishment or a levy treats it differently from the goods around it. The goods serve a town anywhere in Tokugawa Japan. Where a good matters only in some regions, its entry says which. Each good has the unit the ruleset stores it in and, where sources measured it differently, the measure to convert from.

The list differs from those of the other sketches more by what is missing than by what is added. There is no bread and no flour: rice was hulled on the farm, polished in the town and boiled whole at home, so the mill and the oven of the European sketches have no counterpart. There is no butcher's meat, no milk, butter or cheese, no wool, no wine or beer, and no livestock but working horses and oxen. What is added is a group of goods the others lack altogether, the fertilisers that farmers bought.

Grain and staple foods:

- brown rice (kg; sources measure it by the koku, about 150 kg, and the bale), hulled but not polished, the form in which rice was assessed, taxed, paid out as stipends, shipped and traded wholesale;
- white rice (kg), polished from brown rice by rice-polishers in the towns, the form in which townspeople and samurai ate it. It is a good of its own because it is a different step in the chain, with its own makers and price, and because a diet of it with little else causes beriberi (see Demography and health);
- barley (kg), with naked barley, the winter crop of drained paddies and dry fields, boiled with rice or in place of it by most country households;
- wheat (kg), a winter crop grown for noodles and as the second ingredient of soy sauce;
- millets and buckwheat, as one good (kg), the grains of dry fields, hills and the north, and of the poor;
- soybeans and other pulses, as one good (kg), eaten as bean curd and bean paste, and the fodder of horses;
- miso (kg), fermented paste of soybeans, grain and salt, the daily relish of nearly every household, much of it made at home;
- soy sauce (litre), brewed from soybeans, wheat and salt by specialist makers, a town condiment in this period and one of the goods the Kinai shipped to Edo.

Rural units hold their rice in the husk, in which it keeps for years, and hull it as they sell it or pay it; the ruleset stylises this as a stock of brown rice with a lower rate of loss.

Other food:

- garden produce, vegetables and fruit, as one good (kg), with the giant radish and the pickles made from it;
- fresh fish and shellfish (kg), eaten within a day or two of the catch, so that a great city needs a fish market that meets daily;
- dried and salted fish, with seaweed, as one good (kg), which keeps and travels: salted salmon and yellowtail, dried bonito, and kelp from Ezo;
- salt (kg), evaporated from seawater on the tidal flats of the Inland Sea, where Akō and the other salt domains made it for the whole country;
- sugar (kg), imported through Nagasaki and from Ryukyu through Satsuma, a costly good;
- tea (kg), grown at Uji near Kyoto and widely elsewhere, drunk by all classes by the end of the period;
- vegetable oil (litre), pressed from rapeseed and cottonseed, the lamp oil of every household that could afford a light, and a cooking oil;
- oilseeds, rapeseed and cottonseed, as one good (kg), the pressers' material. Rapeseed was a winter crop of Kinai paddies grown for sale;
- game, wild fowl and eggs, as one good (kg): duck, goose, pheasant and small birds netted for the market, boar and deer sold in the cities as "medicine" (*kusurigui*), and hens' eggs. The volume was small. Samurai and richer townspeople ate it, and a bird was the dish of a formal meal and a customary gift. From 1685 the taking and sale of birds and animals was restricted (see The Laws of Compassion).

Drink and tobacco:

- sake (litre; by the koku of 180 litres and the cask of 4 to, about 72 litres), brewed in winter from polished rice by licensed brewers, each with a fixed quota of rice (see Intervention in dearth). The brewers of Itami and Ikeda in the Kinai shipped it to Edo in casks;
- tobacco (kg), a new crop that the bakufu repeatedly forbade on taxed fields and that spread regardless.

Fertiliser:

- dried fish (kg), sardines and herring dried whole or pressed for their oil and sold as cake, caught on the coasts of the Kantō, the Inland Sea and Kyushu and sold through Osaka's fertiliser merchants to the cotton and rapeseed growers of the Kinai;
- oil cake (kg), what is left of rapeseed and cottonseed after pressing, sold back to farmers;
- night soil (kg), human waste collected from the houses of towns by farmers of the surrounding villages or their agents, carried out by boat and cart, and paid for (see Water and public works).

Grass and leaves cut on common land, the chief fertiliser of villages away from the towns, are not a good; they come to a holding through its common rights (see Common rights and water).

Fuel and light:

- firewood (kg);
- charcoal (kg), the fuel of braziers in town houses and of smiths;
- candles (kg), of vegetable wax, costly, used by the rich and at night work; ordinary households burned oil.

Water:

- water (litre), as in the High Medieval France sketch: a well, a conduit or a stretch of river has a capacity, a flow in cubic metres a day, and households draw from it up to that capacity.

Building materials:

- timber (m³), cypress, cedar and pine, the material of nearly every building, floated down the rivers from domain forests and stockpiled in the cities' lumber yards against the next fire;
- bamboo (kg), for wall lath, fences, scaffolding, pipes and hoops;
- building stone (m³), for castle walls, foundations, embankments and bridge piers, not for houses;
- lime and plaster, as one good (kg), for the plaster that fireproofs storehouses and the walls of better houses;
- roof tiles (piece; by the thousand), on castles, temples, storehouses and, where the law allowed, houses;
- thatch, reed and straw for roofing, as one good (kg), with the wooden shingles of town roofs counted as timber;
- floor mats (piece), the rush-covered straw mats that floor the rooms of samurai and merchant houses. A tenant brought his own, and their number and quality marked a household's standing;
- paper (kg; by the ream), made from mulberry bark in mountain villages as a winter trade, and used for windows and partitions as well as for the accounts, registers and letters that government and commerce ran on. Several domains bought their villages' whole output to sell in Osaka.

Cloth and clothing:

- seed cotton (kg), as picked, the Kinai's chief cash crop;
- ginned cotton (kg), about a third of the seed cotton's weight, sold for spinning and as wadding for winter clothes and bedding;
- cotton yarn (kg), spun by women in farm and town households;
- cotton cloth (m²; by the bolt of about 3.6 m²), woven in farmhouses and sold white or dyed with indigo, the everyday cloth of commoners, which in the course of the seventeenth century replaced hemp;
- raw silk (kg), until the 1680s mostly Chinese silk imported through Nagasaki, and after that increasingly reeled at home;
- silk cloth (m²), woven above all in the Nishijin quarter of Kyoto, and worn by the samurai, the rich and, against the sumptuary laws, by merchants;
- hemp and ramie, as one good (kg);
- hemp cloth (m²), for summer robes and formal dress, bleached at Nara, and for sacking, nets and sails;
- dyestuffs, as one good (kg), chiefly the indigo of Awa, with safflower for red;
- clothing (piece), new and second-hand. The trade in used clothes was one of the largest in every town;
- footwear (pair), straw sandals, which lasted days, and wooden clogs;
- straw wares, rope, sacks, mats and rice bales, as one good (kg), made by farm households in winter and needed wherever rice was moved.

Animal products:

- hides and leather, as one good (hide), tanned and worked by a separate status group (see Statuses of person), for armour, harness, drums and the soles of sandals. Deer hides were a large import.

Metals:

- iron (kg), bar iron and steel smelted with charcoal from iron sand in the mountains of the west;
- tools and ironware (kg), hoes, sickles, kettles, knives and saws;
- nails (kg);
- copper (kg), mined in the north and in Shikoku, refined in Osaka, and from the 1680s the chief export at Nagasaki;
- copper and brass ware (kg), pots, kettles, pipes, mirrors and the fittings of temples;
- precious metal (kg), silver and gold as bullion, from mines the bakufu held;
- arms and armour (kg), swords, spears, bows, matchlock guns and armour, all bought by one status only.

Wares and vessels:

- pottery (kg), for kitchens and storage;
- porcelain (kg), made at Arita in Kyushu from the early seventeenth century, sold across the country and exported by the Dutch and Chinese;
- lacquerware (kg), bowls, trays and boxes, the tableware of households above the poorest;
- barrels and tubs (piece), the coopers' casks in which sake, soy sauce, oil and miso travelled, and the buckets of every household;
- medicines (kg), most of them drugs imported from China through Nagasaki and ginseng from Korea through Tsushima;
- books (piece), printed from carved woodblocks by commercial publishers in Kyoto, Osaka and Edo, and sold and lent to townspeople in editions of hundreds and thousands, which the manuscript books of the other sketches never were;
- vessels, boats and ships, held as carrying capacity (tonne of burden).

Fodder and working animals:

- fodder (kg), cut grass, straw and bran, with pulses counted under their own good;
- horses (head), for the saddle and above all for the pack, since goods went by road on horses' backs;
- oxen (head), for ploughing in the west and for carts in and around Kyoto.

That is 64 goods, inside the design's ceiling of 100.

## Food supply

### Paddy, dry field and water

Arable land was of two kinds, and the land registers kept them apart. Paddy (*ta*) is levelled, banked and flooded for rice. Dry field (*hata*) is everything else: barley, wheat, millet, beans, vegetables, cotton, and the house plot with its garden. The ruleset gives each rural unit its paddy, its dry field, its house land, its wood and its grassland as separate quantities.

Paddy needs water at set times, in a set depth, from the first ploughing in May to the draining of the field in September, and the water is never one household's. It comes from a river by a weir and a canal, or from a pond that stores the winter's rain, and one canal or pond serves many holdings and often many villages (see Common rights and water). So a rural unit's rice harvest is limited by its water as well as by its land and labour, which is not true of any crop in the other sketches. The ruleset gives each rural unit a share of a named source, and a source a capacity that varies with the year's rain.

Rice was grown every year on the same field without fallow. The flooding itself carries nutrients and suppresses weeds, and the land was manured. There is no rotation with fallow courses as in the European sketches, and the whole of the arable is cropped each year.

Wet rice takes a great deal of labour at fixed times: raising seedlings in a bed, ploughing and puddling the flooded field, transplanting every seedling by hand in the few weeks of the rains, weeding three times in the heat, and keeping the water. The sketch starts at 300 to 450 days of work a hectare a year for rice (estimate from the farm manuals of the period and from later surveys, which show less as tools improved). A household of two or three working adults could manage half a hectare to a hectare, and no more without servants. Transplanting was done by households working each other's fields in turn.

### Seed and yields

* Assessed yield. The surveys graded every field and assigned each grade a yield in brown rice. Under the standards of Hideyoshi's survey of the 1590s, which later surveys followed with local variations, superior paddy was rated at 1.5 koku a tan, medium at 1.3, inferior at 1.1, superior dry field at 1.2, medium at 1.0 and inferior at 0.8, and house land at 1.2. In the ruleset's units superior paddy is about 2,250 kg a hectare and inferior about 1,650 kg.
* Actual yield. No series of measured yields exists for the period. The estimates in Hayami and Miyamoto (1988), as usually quoted and not checked against their table, put the country's real output at 30.6 million koku on 2.84 million chō of arable around 1700, an average of about 1.08 koku a tan, or 1,600 kg of brown rice or its equivalent a hectare, counting dry fields. Good Kinai paddy did much better. The sketch starts paddy in the calibration region at 1.6 koku a tan, about 2,400 kg a hectare, with a range of 1.2 to 2.2 (estimate, between the survey grades and the two koku and more that Kinai villages reported in the eighteenth century).
* Seed. Transplanting uses little seed. The sketch starts at 60 kg of rice in the husk a hectare, with a range of 30 to 90, about 4 to 8 shō a tan (estimate from the rates the farm manuals discuss; *Nōgyō zensho* argues for sowing thinly). Against a crop of about 3,400 kg a hectare in the husk that is a yield of more than fifty to one, where the European sketches have three to six to one. Seed is about 2% of the crop and is held back like seed in the other sketches. The share is small, so it matters mainly in a dearth, when a household that eats its seed rice loses the next crop.
* Winter crops. Barley or wheat on a drained paddy gave about 1.0 to 1.3 koku a tan, 1,100 to 1,500 kg a hectare (estimate).

A hectare of good paddy thus fed, after seed, five to eight times as many people as a hectare of wheat in the Late Medieval England sketch, and the same hectare could carry a second crop.

### Double cropping and cash crops

* Double cropping. In the Kinai and the south-west, where winters are mild, a paddy that could be drained after the rice harvest was ridged and sown with barley, wheat or rapeseed, harvested in May and June before the rice went in. The sketch starts with 30 to 60% of Kinai paddy double-cropped (estimate; undrained and low-lying paddy could not be). North of the Kantō there was one crop.
* Cotton. Cotton was the Kinai's chief crop for sale. It was grown on dry fields and on paddy, where growers alternated it with rice from year to year or planted the two in strips. In villages of Kawachi and Settsu for which records from the early eighteenth century survive, cotton took from a third to more than half of the arable (Hauser 1974). The sketch starts seed cotton at 600 to 1,200 kg a hectare, a third of it lint (estimate from later yields).
* Rapeseed, for lamp oil, was the winter cash crop, and tobacco, tea, vegetables for the cities, indigo and mulberry were others.
* The lord taxed the land as though it grew rice. A paddy planted to cotton was assessed in rice at its grade, and the grower sold cotton to pay in silver or bought rice to pay in kind. The bakufu forbade cash crops on taxed paddy more than once and was not obeyed.

A rural unit therefore chooses, each year, how much of its land to put to rice, to a second crop and to cash crops, within its water, its labour and its fertiliser. The Late Medieval England sketch has the same kind of choice between arable and pasture.

### Fertiliser

Land cropped every year, and twice a year, has to be fed. A holding had three sources.

* Grass, leaves and brushwood cut on the village's common land and trodden into the paddy green or composted with stable litter. This cost only labour, and needed several times the area of the fields it fed. As the commons were ploughed for new fields in the seventeenth century, grass ran short in the plains.
* Night soil and household waste from the towns, which farmers within a short haul by boat or cart collected and paid for.
* Bought fertiliser: dried sardines and herring, and the cake left from pressing oil. This was the manure of cotton and rapeseed, and its use distinguishes the commercial farming of the Kinai. It was the largest money cost of a Kinai farm (Smith 1959). The sketch starts bought fertiliser at a quarter to a half of the value of a cotton crop (estimate from Smith's and Hauser's accounts of farm budgets, all later than the period).

The ruleset gives each crop a yield that depends on the fertiliser applied, and each rural unit a supply of common grass, so that a unit short of grass must buy or accept lower yields. No other sketch has an input bought in a market that sets the yield of the staple.

### Year-to-year variation

Irrigated rice is steadier than rain-fed wheat, since the water is stored and shared, but it fails in several ways, and they differ by region.

* Drought, in the pond-fed country of the Kinai and the Inland Sea, when the ponds do not fill.
* Flood and typhoon, in the river plains, at flowering and before harvest.
* Cold summers, in the north-east, where a wet and sunless July stops the grain from setting. These failures were the worst and could be total.
* Insects, in the west, as in 1732.

The sketch starts the Kinai at a coefficient of variation of 0.12 to 0.18 for the rice yield and the north-east at 0.25 to 0.35, strongly correlated within a region and weakly between the west and the north-east (estimates; no series of yields was found, and prices understate the variation because the rice market spread it). The independence of the regions is what made a national market in rice an insurance, as Egypt's harvest was for Rome in the Imperial Rome sketch.

The bad years of the period were 1674 and 1675, after floods, and 1680 to 1682, when rice in the western market rose from its usual 45 to 50 monme a koku to 61, and in Edo from 0.8 or 0.9 ryō to 1.4 (Iwahashi 1981).

### Storage and loss

* Rice in the husk keeps for several years, and reserves against famine were stored that way. Brown rice in straw bales keeps through one winter and deteriorates in the heat and damp of the following summer, so tax rice was sold within the year, and old rice sold at a discount.
* The sketch starts losses at 3% a year for rice in the husk in a plastered granary, 6 to 10% for baled brown rice, and 2 to 5% of a cargo wetted or lost at sea (estimates).
* White rice keeps weeks. Sake was brewed in winter and drunk within the year. Miso, soy sauce and pickles keep a year or more, and were how vegetables, beans and salt were stored.

### Carriage

Goods moved by water wherever they could, and on land by pack-horse and on men's backs, hardly ever on wheels.

* Roads. The highways carried no wagons. Ox carts worked in and around Kyoto and handcarts in Edo; elsewhere a load went on a horse or a porter. A pack-horse load was fixed at 40 kan, about 150 kg, which is one koku of rice, and a porter's official load at 5 kan, about 19 kg; a man with a carrying pole in a town moved three times that over a short distance.
* The relay. On the highways goods were carried from one post station to the next, where they were unloaded and loaded onto that station's horses. The stations held the monopoly of carriage on their stretch in return for carrying official travellers and goods at low fixed fares or free (see Alternate attendance). Private goods paid about twice the fixed fare, by agreement.
* Cost by road. The sketch starts the fixed fare at 45 mon for a pack-horse load over one ri on the main highway, which is about 1.1 monme a tonne-kilometre at 15 base units to the mon, and double that for private goods (estimate of the order of the bakufu's fare schedule of 1711, which was not checked; the fares of the 1680s were lower). At the lower figure, carrying a koku of rice 10 km costs about 1.7 monme, 3.5% of its value at 50 monme, and 100 km costs 35%. Rice did not travel far by road.
* Rivers. Flat-bottomed boats carried 5 to 30 tonnes on the navigable rivers. On the Yodo between Fushimi, the port of Kyoto, and Osaka, about 45 km, a boat went down in half a day and was towed up by its crew in a day. The sketch starts river carriage at a fifth of the fixed road rate downstream and two-fifths upstream (estimates).
* The sea. Coasting ships with one square sail carried 30 to 150 tonnes and by the end of the century more. Regular cargo lines ran between Osaka and Edo, about 700 km, from 1619, taking ten days to a month. Between 1670 and 1672 the bakufu had the merchant Kawamura Zuiken organise two circuits for its own tax rice from the north: the eastern, down the Pacific coast to Edo, and the western, from the Sea of Japan coast through the straits of Shimonoseki and the Inland Sea to Osaka, with marked channels, pilots, and ports of refuge. The domains of the north used the western circuit from then on, one voyage a year, in the sailing season. The sketch starts sea carriage at one-twentieth of the fixed road rate (estimate; the ratio between road and sea was wider than in the European sketches because the road had no carts).
* Delivery of the tax. A village carried its tax rice to the lord's granary or to the nearest river landing or port at its own cost, up to a distance the lord's rules set, commonly five ri, about 20 km, beyond which the lord paid. It is a labour and carriage levy tied to another levy.

A great city on the water, with Osaka as the worked example:

* Osaka stands at the mouth of the Yodo, at the eastern end of the Inland Sea. Rice and goods from the west and the north came in by sea, those of the Kinai and Kyoto came down the river, and what Osaka sent to Edo went out by sea. Seagoing ships anchored at the river mouths and unloaded into lighters, which carried goods through the city's grid of canals to the warehouses on their banks. In 1684 Kawamura Zuiken cut a new straight channel, the Aji river, through the delta to let the floods out and the lighters in.
* Osaka had almost no cart traffic and no need of it. The canals were its streets for goods, and a warehouse had a landing.
* The lines to Edo were run by shipowners under contract to groups of wholesalers, who in 1694 formed leagues in both cities, the Ten Groups in Edo and the Twenty-four Groups in Osaka, to share losses at sea among the owners of cargo and to control the shipmasters.

### Markets and wholesalers

* A castle town was meant to be the one market of its domain. The lord settled merchants in wards by trade, gave named wards or merchants the sole right to deal in rice, fish, salt, cloth or paper, and forbade trading in the villages beyond a few necessities. The ruleset expresses this as the High Medieval France sketch expresses its market rule: a good sold in the domain must pass through a named market or a named body of dealers.
* The rule leaked. Country towns and villages in the Kinai dealt in cotton, oil and fertiliser on their own account, and the wholesalers of Osaka spent the next century complaining of it (Hauser 1974).
* Trade in a great city ran through three tiers. A wholesaler (*ton'ya*) received goods on consignment from a region or in a line of goods, stored them, sold them for a commission and often advanced money to the producers. A broker (*nakagai*) bought from wholesalers and sold to retailers. Retailers and pedlars sold to households. Osaka's great markets were specialised: rice at Kitahama and then Dōjima, vegetables at Tenma, fish at Zakoba, each with its own body of wholesalers through whom all sellers had to pass.
* Retail prices were not regulated as the assize of bread regulated them in the other sketches. There was no loaf. Rice shops polished brown rice and sold it white by measure at a posted price that followed the wholesale market.
* Households bought daily necessaries on account at shops that knew them and settled twice a year (see Calendar). Mitsui's drapery in Edo, opened in 1673, broke with this by selling for cash at fixed prices, and became the largest shop in the country.
* What moved through a great city is known from one list, of the goods that entered and left Osaka in 1714, after the period and at the higher prices that followed the recoinages. Goods worth 286,561 kan of silver came in and 95,799 kan went out, the difference being what the city ate, burned and wore, and what left unrecorded. The largest arrivals by value were rice (40,814 kan, merchants' rice only), rapeseed (28,049), timber (25,751), dried sardines for fertiliser (17,760), white cotton cloth (15,750), paper (14,464) and iron (11,804). The largest departures were rapeseed oil (26,005), striped cotton cloth (7,066), copper for Nagasaki (6,588), white cotton cloth, cottonseed oil and used clothing (Ōishi's edition of the list, which shows that the printed version in common use leaves out the oils).

### The Osaka rice market

The mechanism that set the period apart was the sale of tax rice. A lord's income was rice in a granary in his castle town; his costs were silver and gold owed in Edo, on the road and to his creditors. Osaka was where the one was turned into the other.

* Domain warehouses. A domain of the west or the north kept a compound in Osaka, a *kurayashiki*, with a landing on a canal, storehouses, an office and a few resident samurai. Osaka had 91 of them in 1673 and 124 in 1730 (Schaede 1989, citing a Japanese study of 1940). Each autumn and through the following months the domain shipped there the tax rice it did not need at home.
* The agents. A warehouse was managed by a *kuramoto*, at first a samurai of the domain and from the 1660s usually an Osaka merchant, who arranged the sales. A second merchant, the *kakeya*, received the proceeds, kept the domain's account, remitted money to the domain's compound in Edo, and lent to the domain against the next year's rice. The two offices were often held by one house.
* Sale by tender. The warehouse announced a lot and invited bids from the rice brokers it admitted. The highest bidder paid a deposit and, within a set number of days, the balance, and received a rice bill (*kome kitte*), the warehouse's undertaking to deliver a stated quantity of rice to the bearer.
* Rice bills. In the seventeenth century a bill was meant to be paid for at once and exchanged for rice within days. Brokers instead held and sold the bills, which passed "through more than ten hands", as a decree of 1654 complained, while the rice stayed in the warehouse. The bakufu forbade bills not backed by rice in 1652, forbade trading in bills and limited a bill's life to thirty days in 1660, and cut that to ten days in 1663, with no effect: buyers paid within ten days, left the rice where it was and went on trading (Schaede 1989). By about 1700 a bill stood for a standard ten koku, warehouses issued bills against rice that had not yet arrived, and the bill had become a negotiable claim on a domain.
* The market place. Brokers met daily in the street in front of the house of the merchant Yodoya at Kitahama. In 1688 the magistrates, to clear the street, told them to meet across the river at Dōjima, and the market settled there in 1697 (Schaede 1989).
* Trading "on the book". Beside the trade in bills there grew up, before the end of the century, a trade in which nothing was delivered: buyers and sellers contracted for a standard quantity of a named domain's rice, entered the bargain in a book, and settled the difference in price at the end of a term. The bakufu treated it as gambling until 1730, when it authorised the Dōjima exchange and the book trade with it. In its eighteenth-century form, with standard contracts, fixed terms and clearing houses, it met every test of a modern futures market (Schaede 1989; Takatsuki 2022). Within the period it existed, was illegal and is poorly recorded.
* Money-changers. Payments in the market were made by transfers on the books of money-changers (*ryōgae*), who took deposits, issued notes payable on demand, lent on the security of rice bills, and bought and sold gold against silver. Ten of the largest were given oversight of the trade by the city magistrates between 1662 and 1670, and from 1691 groups of exchangers remitted the bakufu's own money from Osaka to Edo.
* Volume. The tax rice sold in Osaka each year around 1700 is usually put at 1 to 1.5 million koku, 150,000 to 225,000 tonnes, beside a smaller quantity of rice shipped by merchants on their own account (the figure of the Japanese reference works and of the general literature, such as Nakai and McClain 1991; no count for the period was found). That is three to five times what the people of Osaka ate. Most of it was sold on to Kyoto, to the Kinai's cotton villages, to sake brewers and to deficit regions.

What the simulation needs from this is less than the whole. A lord's rice has to be able to leave his rural units as a levy in kind, travel to a market in another city, be sold there by an agent at that market's price, and come back as money or go on to a third place as a remittance. The price of rice in the reference town then follows Osaka's price less carriage, and the lord's income moves with a price he does not control. Rice bills and the book trade change who holds the stock and who bears the risk between harvest and consumption. The sketch treats the bill as a way of holding stock that stays in another actor's warehouse, and leaves the book trade out, as a market in price risk that moves no rice (see What the mechanisms must express).

### Foreign trade

The law confined trade with the outside to four places, each with one partner.

* Nagasaki, a bakufu city, received Chinese junks and one or two Dutch ships a year. The Dutch were kept on an islet in the harbour and, from 1689, the Chinese in a walled compound (Kaempfer 1999, who lived on the islet from 1690 to 1692). Imports were raw silk and silk cloth, sugar, medicines, dyestuffs and books. Exports had been silver, of which Japan was one of the world's great producers early in the century. As the mines failed the bakufu forbade the Dutch to take silver in 1668, capped the yearly value of the trade in 1685, limited the number of junks in 1688, and paid increasingly in copper, which was refined in Osaka.
* Tsushima, whose lord traded with Korea through a compound at Pusan, importing Chinese silk and Korean ginseng for silver.
* Satsuma, whose lord controlled the kingdom of Ryukyu and took its sugar and the Chinese goods of its tribute trade.
* Matsumae, whose lord held the monopoly of trade with the Ainu of Ezo: salmon, kelp, furs and herring, which in the next century became fertiliser for the Kinai.

Imported raw silk still fed Kyoto's looms in the period, and home-grown silk replaced it over the following decades. For a town on the map the effect is small. Its outside world is the rest of Japan, reached through Osaka, and the foreign gateways matter as the source of a few goods and as the place where metal left a country that had no other use for a balance of payments. The mines, held by the bakufu, are where new money entered.

### Stockholders

* Farm households hold their own food and seed in the husk and sell what is left after tax in small lots through the year.
* The lord's granary in the castle town receives the tax rice of the domain, pays stipends from it, and ships the rest.
* Samurai households receive a year's rice in three instalments and sell what they do not eat (see The stipend).
* Castle garrisons held a reserve of rice by the bakufu's order, turned over each year, which served in famine.
* Domain warehouses and the holders of their bills hold the country's commercial stock in Osaka.
* Rice merchants and polishers hold weeks of stock in every town, and sake brewers buy their year's rice in autumn.
* Town households of the poorer sort buy white rice every few days.

The design's stock release rule applies to all of them. A lord sells on his own schedule, pressed by the dates his payments fall due in Edo and to his creditors more than by the price, and a lord in debt sells early and cheap.

### Consumption per head

The ruleset gives consumption by age and sex as fractions of an adult male equivalent.

- Staple grain. The standard ration of the period, the daily allowance on which a lord kept a man, was 5 gō of brown rice a day, 0.9 litres or about 0.75 kg, which is 1.8 koku or 270 kg a year. It was a wage as well as a diet, and more than a man ate. The rule of thumb was a koku a head a year across all ages, about 150 kg. The sketch starts at 200 to 230 kg of grain per adult-male equivalent a year, about 0.55 to 0.63 kg a day, or 150 to 170 kg a head across all ages (estimate, from a need of 2,400 to 2,800 kcal a day with 80% from grain).
- Which grain. Townspeople and samurai ate white rice. Country households ate rice mixed with barley and millet, in proportions that depended on their land and their region. The sketch starts country households in the Kinai at half rice by weight and elsewhere at a third (estimate; Hanley 1997 argues that peasants ate more rice than older accounts allowed, and the share is disputed).
- Soybeans, as bean paste, bean curd and soy sauce: 15 to 25 kg a head a year (estimate).
- Fish: 10 to 30 kg a head a year in a town on the coast or a river, and little inland (estimate). It is the animal food of the diet.
- Game, wild fowl and eggs: under 1 kg a head a year across a town, most of it eaten by samurai and richer townspeople (estimate; no figure was found). It is too scarce to substitute for fish.
- Vegetables and pickles: 80 to 120 kg a head a year (estimate).
- Salt: 8 to 12 kg a head a year, more than in the European sketches because bean paste, soy sauce and pickles are made with it (estimate).
- Sake: 20 to 50 litres a year for an adult man in a town (estimate).
- Lamp oil: 5 to 10 litres a household a year (estimate).
- Fuel: 1 to 1.5 t of firewood a household a year or its equivalent in charcoal, less than in the European sketches, for cooking and a brazier and not for heating a room (estimate).
- Cotton cloth: one to two bolts a head a year (estimate).
- Water: 10 to 20 litres a head a day, and more for dyers, brewers and bathhouses (estimate).

A household of four, about 3 adult-male equivalents, needs about 640 kg of grain a year. For this check, assume a labourer in Osaka who earns 1 monme a day without food for 300 days, 300 monme a year. That is an assumption about one household, not what the simulation pays.

- Eaten as white rice, the grain is about 4.7 koku of brown rice before polishing, which at 50 monme a koku costs 235 monme, and with the polisher's and retailer's margin about 260 (estimate), 87% of the wage.
- Eaten as half rice and half barley, at about 60% of the price of rice for barley, it costs about 200 monme, two-thirds of the wage.

Kumon (2020) finds from servants' contracts that a farm labourer's yearly wage between 1660 and 1750 bought about two bare subsistence baskets, each the keep of one adult for a year, where an English labourer's wage kept seven adults. It is the lowest figure of any society for which the calculation has been made. The household of this check is in the position of the Paris labourer of the High Medieval France sketch, not the English one of 1450: it lives on the edge, a second earner is necessary, and a doubling of the price of rice is hunger unless it can fall back on cheaper grain. A household's ladder of wants has to say which grain it eats at each level of income.

Prices, as starting values:

- brown rice at 50 monme a koku in Osaka, about 0.33 monme a kilogram. In the western market series it stood between 37 and 61 monme in every year from 1661 to 1695, with a mean near 47, and in Edo between 0.7 and 1.4 ryō a koku with a mean near 0.9 (Iwahashi 1981, a merchant's series from Hiroshima and a bakufu series for Edo). The common saying that a koku cost a ryō was near enough;
- barley at about 60% of the price of rice by volume, soybeans at about 60 to 70% (estimates from the ratios in later series; Kumon 2020 uses 0.63 for beans);
- sake at about 1 to 1.5 monme a shō, 0.55 to 0.8 monme a litre (estimate).

The price in a castle town that shipped rice to Osaka was Osaka's less the cost of carriage and handling; in Edo it was Osaka's plus the same.

### Intervention in dearth

The rulers of this period drew their income from the sale of rice. That divided their interest in its price in a way that has no counterpart in the other sketches.

* Remission. The land tax was assessed on the standing crop in most domains (see The land tax), so a bad harvest lowered the tax, by the inspectors' judgement and after petition. It is the first relief and built into the levy.
* Loans and grants. A lord lent seed and food rice to villages after a failure, to be repaid over years, and gave rice outright to those who could not repay.
* Closing the border. A domain forbade the export of grain in a bad year. It is the export ban of the High Medieval France sketch, with the domain as the jurisdiction.
* Sake. From 1657 every brewer held a licence stating how much rice he might brew, and when rice was short the bakufu and the domains cut brewing to a fraction of the licensed quantity, to keep rice for eating. The licences were surveyed again in 1666 and 1697, and for some years after 1697 brewing was held to a fifth of the quantity then recorded. Dated cuts within the period were not found. It is a levy-free rationing of an input by decree, and it was the bakufu's main lever on the demand for rice.
* Orders against cornering, and orders to holders of stock to sell.
* Relief in towns. A lord opened a shelter where the destitute were fed gruel. Kanazawa is the worked example: in a time of dearth the domain built a relief station outside the town in 1670, which held between one and two thousand people within a month of opening and remained a standing institution for two centuries (McClain 1982).
* Granaries. Castles held reserves, and some domains set up village granaries that lent rice in spring to be repaid with interest after harvest; Aizu's, founded under Hoshina Masayuki in the 1650s, was the model. The ruleset expresses both with the public stockholding of the Imperial Rome sketch.
* Support of the price. When harvests were good and rice cheap, the lords and their retainers were poorer. In the 1720s and 1730s the bakufu bought rice, ordered merchants to buy, restricted shipments to Osaka and legalised the book trade, all to raise the price. This is after the period, but the interest behind it was already present, and the ruleset should be able to express an actor that intervenes when a price falls below a threshold as well as when it rises above one.

### The Laws of Compassion

From 1685 until the first days of 1709 the fifth shogun, Tsunayoshi, issued a long series of orders protecting living things, known together by this name. They were not one law.

* The first, in 1685, took birds and shellfish out of the shogun's own kitchen and forbade the tying up of dogs and cats where he passed.
* From 1687 the orders were widened and enforced. Sick people, oxen and horses were not to be abandoned, and dogs were to be registered and fed. The shogun's hawking was given up. The keeping of live birds, fish and turtles for sale as food was forbidden (as the usual accounts have it; the order was not checked).
* In 1695 the bakufu built kennels outside Edo that came to hold some 82,000 dogs, and charged their keep to the city's wards and to the villages around it (the form of the charge was not checked).
* The orders bore hardest on Edo and on the bakufu's own lands, and the domains enforced them as they chose. Fishermen kept their trade, and villages could still kill animals that damaged crops, under licence.
* The sixth shogun withdrew most of them within days of Tsunayoshi's death (Bodart-Bailey 2006; Kaempfer 1999 describes them in force).

For the ruleset they are a ruler's ban on the taking and sale of a good, the game and wild fowl of the goods list, with a first and a last year, a jurisdiction and a level of enforcement, and a standing charge on the wards for an establishment the ruler ordered. A scenario set in Edo after 1687 needs both. The reference town needs at most a smaller supply of that one good.

## Labour

### Statuses of person

Everyone belonged by birth to a status, and a status was more than a rank. It was membership of a self-governing group—a lord's band of retainers, a village, a ward, an outcaste community, a temple—that owed the lord a named duty and in return held the right to its occupation (Howell 2005). The duty of samurai was military and administrative service, of peasants the land tax, of townspeople the ward's labour and money dues, of outcastes the work others would not do. A person was registered in one group, lived where that group lived, and dealt with the authorities through its head.

* Samurai (*bushi*). Retainers of a lord, about 6 to 7% of the population with their families. They were ranked in many grades, from elders with thousands of koku to foot soldiers with a few, and the grade fixed the stipend, the size and place of the house lot, the number of attendants and the right to an audience. They lived in the castle town on land the lord assigned, and by this period could neither farm nor trade.
* Peasants (*hyakushō*). About 80 to 85% of the population. Within the village the registered holders of taxed land (*honbyakushō*) were the members of the village, with a voice in its assembly and a share in its commons and water. Those with no registered land (*mizunomi*) and the hereditary dependants of a holder (*nago*, *genin*) lived in the village without those rights.
* Townspeople (*chōnin*). In law a townsman was a householder who owned a lot in a ward and bore its duties. His tenants, and their tenants, were residents of the ward without a voice in it (see Tenure). Merchants and artisans were not separate statuses in practice.
* Clergy. Buddhist priests and nuns, shrine priests and mountain ascetics, under the magistrate of temples and shrines, each sect governed through its head temple.
* The court nobility in Kyoto, a few hundred households on small stipends, who matter to the ruleset only as a market for luxuries.
* Outcastes. Communities called *kawata* by themselves and *eta*, a term of abuse, by others, held the monopoly of dead cattle and horses, of leather, and of certain footwear and lamp wicks, and owed the lord guard and execution duties. *Hinin* were registered beggars under their own headmen, who policed the unregistered poor and worked the jails and relief shelters. Both lived in assigned quarters outside towns and villages, about 1.5 to 2% of the population together, with more in the Kinai (estimate from later counts).

The incidents of status that the ruleset has to express are: where a person may live; which occupations are open; through whom taxes and orders pass; what dress, house and goods are allowed (see Classes); and how the person is counted. Movement between statuses was not provided for. It happened at the edges: a peasant's son hired as a lord's menial was treated as of the house while his term lasted, a rich merchant might be granted a surname and sword for a loan, and a samurai without a master (*rōnin*) lived among townspeople. No person was owned, and the sale of persons was forbidden. The Imperial Rome sketch's slavery has no counterpart; what stood nearest to it was long service contracted by a parent for an advance.

### Households

The unit of every register and every duty was the house (*ie*), a line that held a name, a holding or a business and a place in its group, and that was meant to pass undivided to one heir. A house with no son adopted one, often as a daughter's husband. Younger sons left as servants or adopted heirs, or were set up as branch houses if the property allowed.

* Size. In the villages of Suwa that Hayami (1973) reconstructed from the registers, the mean household fell from about seven persons in the 1670s to between four and five in the later eighteenth century, as large households with collateral kin and hereditary servants broke up into small families farming their own land. The period stands at the start of that change. The sketch starts the country household at 5 to 6 persons in the Kinai, where the change came earliest (estimate).
* Town households were smaller. Osaka's three districts in 1689 had 4.7 persons a household, and thirty wards of the castle town of Hikone in 1695 had 3.6 (Saitō 1985).
* Servants. In the mid-seventeenth century something like three households in ten in the country kept a servant, and one in ten by 1800 (Kumon 2020, from Japanese studies of village registers). In Osaka's three districts in 1689 servants were 18% of the population, and in single wards of rich merchants 20 to 23%; in a merchant ward of central Kyoto in 1697 they were 38%; in the thirty wards of Hikone 10% (Saitō 1985).

### Terms of hire

* Service by the year. The usual contract was for a year or half a year, from one fixed changeover day to the next (see Calendar), with board, lodging, clothing and a wage, most of it advanced to the servant's parent at the start. A guarantor answered for the servant's conduct and for the advance if the servant ran away. The bakufu limited a term to ten years, so that service could not be a sale under another name, and dropped the limit in 1698 (Leupp 1992).
* Hereditary service and service for a debt were giving way to short contracts in the period, earliest in the Kinai (Smith 1959).
* Merchant houses. A boy entered a large house at ten to thirteen as an apprentice (*detchi*), unpaid, fed and clothed. At seventeen or so he became a clerk (*tedai*) on a salary held by the house. A few rose to manager (*bantō*), and after twenty or thirty years a man might be set up with capital as a branch house under the parent's name. All lived in, unmarried, and those who did not rise were sent home. In the thirty wards of Hikone in 1695, 47 of 556 male servants were clerks (Saitō 1985). The fullest accounts of the system are from the eighteenth century.
* Craft apprentices served about ten years with a master and then worked for wages or opened a shop if they could find the means and, in a regulated trade, a place.
* Samurai attendants. A retainer had to keep the number of attendants his stipend prescribed (see Military service). By the period most were hired by the year through agencies in the castle town or in Edo and were not hereditary dependants. They were the largest body of wage labour in a castle town.
* Day labour. Porters, carriers, plasterers' mates, dockers and rice polishers were hired by the day. In Edo from 1665 day labourers had to buy a licence tag, at 24 mon a month, from an office the magistrates set up (Leupp 1992).
* Farm labour beyond the household came from servants by the year, from exchange of labour between households at transplanting and harvest, and from day labour paid in rice.

### Occupations

The trades of a town were those of any pre-modern town, with the differences the goods list gives: no millers or bakers, since rice is polished and cooked at home or polished at a shop; no butchers; brewers of sake, soy sauce and bean paste, who needed capital and were often the richest men of a country town; pressers of oil; cotton ginners, carders, spinners and weavers, much of whose work was done in villages; dyers; carpenters, plasterers, roofers, sawyers and mat makers, the building trades being the largest group of artisans in a town that burned often; smiths; coopers; paper makers; and a very large number of carriers, boatmen and pedlars. The service of the samurai produced its own trades: armourers and sword polishers, and the agencies that supplied attendants.

Rural industry needs to be expressed as it is in the Late Medieval England sketch. Kinai villages ginned, spun and wove cotton, pressed oil and brewed, at first on orders from town merchants and then on their own account (Hauser 1974).

### Working hours

* The day ran from first light to dusk, in hours that stretched and shrank with the season (see Calendar), so a working day was about 10 hours of light in winter and 14 in summer, less rests. A building craftsman's day had fixed breaks for meals and tea, and the sketch starts his working time at 8 to 10 hours (estimate).
* The year had few days off. Kumon (2020) estimates from servants' contracts and village rules that farm servants worked about 325 days a year by 1700. The sketch starts at 320 working days for servants and 300 for labourers and craftsmen by the day, who lost days to rain and to want of work (estimate).
* Transplanting and harvest took every hand, including townspeople's country kin.

### Wages

Evidence for wages in the period itself is thin. Most published series begin in the 1720s or later, and the figures here are starting values borrowed from them.

* A man servant by the year: board and clothing, and about 75 monme a year in silver or rice, with a range of 50 to 100. The average cash wage in the contracts Kumon collected is 75 monme for 1650 to 1695, against 55 for 1610 to 1649 and 86 for 1696 to 1706 (Kumon 2020, from the data published with the later version of the paper).
* A woman servant: half to two-thirds of that (estimate).
* A day labourer in a large city: 0.8 to 1.2 monme a day without food, about 55 to 80 mon (estimate from Kyoto and Osaka series of the eighteenth century, in Saito 1978 and Bassino and Ma 2005, on the ground that silver wages moved little between 1700 and 1740).
* A carpenter or plasterer: 2 to 3 monme a day including a food allowance (estimate from the same series).
* A samurai's attendant by the year: 1.5 to 3 ryō, 90 to 180 monme, with rations (estimate from figures of the early eighteenth century in Leupp 1992).
* A clerk in a merchant house: keep, and a salary that reached a few hundred monme a year for a senior man, paid on leaving (estimate).

The design fixes wages and rents by the ruleset in its first version, and that fits the period poorly at one point: after a great fire, craftsmen's wages and the price of timber rose severalfold, and the bakufu answered each time with wage ceilings and price orders (see Fire).

### Associations

The bakufu of the seventeenth century distrusted combinations of traders. Its town edicts forbade merchants and craftsmen to form groups that fixed prices or kept newcomers out, and it tolerated or licensed a group only where the group served a purpose of government.

* Groups licensed for policing: pawnbrokers and dealers in second-hand goods, through whom stolen goods passed; bathhouses; the money-changers.
* Groups that held a privilege in foreign trade, such as the merchants of five cities who bought the Chinese raw silk imported at Nagasaki as a body at a fixed price.
* Craftsmen organised under a master in the lord's service. In the Kinai the carpenters of six provinces were under the hereditary master carpenters of the Nakai house in Kyoto, who allotted official work and collected a levy.
* Licensed numbers. Where the authorities limited entry, the licence became a share (*kabu*): a transferable right to carry on the trade, which could be sold, pawned and inherited. Sake brewers held shares stating a quantity of rice from 1657; bathhouses, hairdressers and others followed.
* Informal groups (*nakama*) of wholesalers in one line of goods existed regardless, with their own rules, entry fees and monthly officers. The leagues of 1694 on the Osaka–Edo route are the largest of the period (see Carriage).

The bakufu turned to licensing associations as an instrument of price control in the 1720s, and the chartered association that paid a yearly fee for its monopoly (*kabunakama*) belongs to the eighteenth century. For the ruleset the period needs a licensed number of places in a trade, held as transferable shares, and a body that may refuse entry to a market. It does not need the French craft guild's wardens, masterpiece and fixed ladder from apprentice to master.

### Institutional households

* The lord's household in the castle: his family, pages, women's quarters, cooks, grooms and guards, fed from the granary.
* The lord's compounds in Edo, with barracks for the retainers on duty there (see Alternate attendance).
* A domain's warehouse compound in Osaka, with a handful of samurai and their servants.
* Temples, from a village temple with one priest to a head temple with hundreds of monks and servants and its own land.
* Great merchant houses, whose living-in staff ran from ten to more than a hundred. The ruleset can treat them as households with servants and an establishment.
* The relief shelter and the jail, staffed by outcastes.
* The licensed quarter of a large town, walled and gated, whose houses held women bound by long contracts against an advance paid to their parents.
* Post-station inns, including the inn reserved for lords.

## Classes

Status put people in groups. Within and across the groups, the ruleset needs classes in the design's sense: bands of households with an order of precedence, a pattern of dependants, a ladder of wants and a kind of dwelling. Precedence and wealth diverge more sharply here than in any other sketch. A foot soldier on eight koku took precedence over a merchant worth a thousand kan of silver, and the law tried to hold consumption to precedence, not to wealth.

Classes are listed from the lowest precedence to the highest. Incomes are a year's, in monme, at 50 monme a koku. Shares are of households in the reference castle town and are estimates from the make-up of castle towns in Rozman (1973) and McClain (1982).

1. Outcastes and registered beggars. Income: fees, alms and the proceeds of their monopolies, 100 to 300; a few headmen were rich. Dependants: family. Dwelling: huts and small houses in an assigned quarter outside the town. Share: 1 to 3%.
2. Servants and living-in staff. Income: keep and 30 to 180. No household of their own; they count in the household that keeps them, and return to the country or move to class 3 when they leave.
3. Back-street tenants: day labourers, porters, pedlars, journeymen. Income: 200 to 400. Dependants: family, all of whom work. Dwelling: one room of about 10 m² in a row house behind a street lot, rented by the month, with shared well, privy and rubbish pit. Share: 15 to 25%.
4. Street-front tenants and small proprietors: craftsmen with a shop, retailers, small brokers. Income: 400 to 1,500. Dependants: family, an apprentice or a servant. Dwelling: a rented shop-house on the street, or a small lot of their own. Share: 15 to 20%.
5. Low retainers: foot soldiers (*ashigaru*) and the lord's menials. Income: 5 to 15 koku in stipend and rations, 250 to 750, eked out with by-work such as making umbrellas or lanterns. Dependants: family. Dwelling: a unit in a barrack row or a small lot in an assigned quarter at the edge of the town. Share: 15 to 25%.
6. Householding townspeople: owners of a street lot with a business, the members of the ward. Income: 1,500 to 20,000. Dependants: family, clerks, apprentices and maids, 3 to 15 in all. Dwelling: a shop-house on the street with a plastered storehouse behind, and often row houses let to class 3. Share: 5 to 10%.
7. Full samurai. Income: a stipend of 30 to 300 koku in a small domain, yielding 12 to 120 koku of rice, 600 to 6,000. Dependants: family and the attendants the stipend prescribes, 2 to 10. Dwelling: a gated house in a walled lot of 300 to 1,500 m², granted with the stipend, in a quarter by rank near the castle. Share: 20 to 30%.
8. Great merchants: the lord's purveyors, rice agents, brewers and money-changers. Income: above 20,000. In Osaka the scale was far greater: Saikaku (1688) calls a man of substance one with 500 kan of silver and a rich man one with 1,000. Dependants: 15 to 100. Dwelling: a large shop-house with several storehouses. Share: under 1%, or a few houses.
9. The domain's elders and senior officers. Income: stipends of 300 to several thousand koku. Dependants: 10 to 50, including their own retainers. Dwelling: a mansion beside the castle's inner moats. Share: about 1%.
10. The lord and his family. Income: the domain's. Dwelling: the castle's residence and the Edo compounds.

Outside the town, a village has its own ladder: landless and dependent households; small holders and tenants with under 5 koku of assessed land; full holders with 5 to 20 koku; and a few houses with 30 koku and more, from whom the headman came and who lent, brewed, and let land. Priests stand beside the order: a parish priest lived like class 4 or 6, and the head of a great temple like class 9.

### Ladders of wants

A ladder states what a household buys as its income rises. The rungs for class 3, as an example:

- grain enough to eat, as rice mixed with barley;
- fuel, salt, bean paste and pickles, and rent;
- white rice in place of the mixture;
- lamp oil, tea, a little fish, and a visit to the bathhouse;
- cotton clothing, bought second-hand, and bedding;
- sake and tobacco;
- floor mats, a chest, pottery and an iron pot of their own.

Above this, classes 4 and 6 add fresh fish, sugar, better cloth, books, lacquerware, a storehouse and its contents, the theatre and the pleasure quarter. Samurai ladders are constrained from the other side: the stipend is fixed, the attendants, horse, arms and dress that the rank requires come first, and what is left buys food. A samurai household's ladder starts with its obligatory spending.

Sumptuary law set a ceiling on each ladder by status. Peasants were to wear cotton and hemp and not silk, to roof with thatch and not tile, and to eat mixed grain; townspeople were forbidden silks of certain kinds, gold and silver leaf, lacquered furniture with gold, houses of three storeys and conspicuous gates; samurai below a given rank were forbidden certain cloths and the use of a palanquin. The edicts were repeated every few years through the period, notably in 1683, which shows both that they were meant and that they were not kept (Shively 1964–65). The ruleset expresses them as a cap by status on the goods a household may consume or the dwelling it may build, with an enforcement level.

### How class is fixed

* Status is fixed by birth, or by adoption into a house.
* Within the samurai, class follows the house's hereditary rank and stipend, which a lord could raise or cut and which fell when the lord's own domain was cut.
* Within townspeople and peasants, class follows tenure: whether the house owns a street lot or registered land, rents on the street, or rents at the back.
* Wealth moved houses between classes 3, 4, 6 and 8 quickly in both directions. Saikaku's stories are about exactly that. It did not move them into classes 5, 7 or 9.

The design fixes class by birth, by occupation and tenure, or by wealth, re-evaluated yearly. The period needs all three at once, with status as an outer limit that wealth does not cross.

## Tenure

### The kokudaka

All land was measured by what it was judged to yield, in koku of brown rice. Surveyors measured each field, graded it, multiplied its area by the yield assigned to the grade (see Seed and yields), and entered the product in a register against the name of the household that worked it. Dry fields and house land were rated in rice too. The total for a village was the village's *kokudaka*, the total for a lord's villages was his, and the figure governed everything that hung on land.

* The village's assessed yield was the base of its land tax and of most other levies and labour dues.
* A holder's assessed yield was his share of the village's tax, and the measure of his standing in the village.
* A lord's assessed yield fixed his rank among lords, the number of men he owed the shogun, the size of his Edo compounds and of his retinue on the road, and his share of the works the shogun assigned.
* A retainer's stipend was stated in koku and fixed his rank and his obligations in the same way.

The assessed yield was not the crop. Surveys were made once and seldom repeated: most domains kept the figures of the surveys of the 1590s to the 1640s, and the bakufu's resurvey of its own Kinai lands in the late 1670s is the main one of the period. New fields were added when found; gains in yield were not. So assessed and real yield drew apart, by different amounts in different places, and a lord's official figure (*omotedaka*), which set his obligations, differed from his domain's internal figure (*uchidaka*), which set his income. By 1700 real output was perhaps a fifth above the registered total for the country (estimate, from the 30.6 million koku quoted from Hayami and Miyamoto 1988 against a registered total of about 26 million).

The ruleset therefore needs an assessment: a number attached to a parcel, a rural unit and an actor, stated in a good, fixed at a survey and changed only by a survey, which serves as the base for levies and for rank. The census-assessed taxes of the Imperial Rome sketch and the fixed quotas of the Late Medieval England sketch are of this family, but neither is in a good, and neither also ranks the ruling class.

### Village land

* The holder. The household entered in the register held the field. It could not be evicted while it paid its share of the tax, it passed the holding to its heir, and the lord's interest was only that the land stay worked and taxed. Above the holder there was only the lord. There is no chain of mesne lords as in the High Medieval France sketch.
* Sale. The bakufu forbade the permanent sale of registered land in 1643, to keep taxpayers on their holdings. Land changed hands all the same, by pawn: a holder borrowed against a field for a term, and if he did not redeem it the lender kept it. The register often still showed the old name.
* Tenancy. The lender who foreclosed usually left the former holder on the land as a tenant. Rent was paid in rice and ran at about half the crop, out of which the landlord paid the tax, so his net was 10 to 20% of the crop (Smith 1959). Tenancy spread through the period, fastest in the Kinai. The sketch starts with 20 to 30% of Kinai arable tenanted (estimate; counts exist only for single villages and mostly later).
* Partition. To stop holdings shrinking below what could pay tax, the bakufu in 1673 forbade a holder with less than 10 koku of assessed land, or a headman with less than 20, to divide it among heirs.
* Size. A full holding was 5 to 20 koku of assessed land, half a hectare to a hectare and a half. Many were smaller. A village of 400 to 500 koku had 40 to 70 households (see Numbers for plausibility and generation).
* Redistribution. In parts of the country, including the Kaga domain, the village and not the household held the arable: it was divided into shares, and every ten or twenty years the fields were reallotted among the shareholders by lot, so that good and bad land and the risk of flood were spread (Brown 1993; Brown 2011). The worked castle town's villages need it. The Kinai does not.
* New fields. Land reclaimed from marsh, lagoon, river bed or upland (*shinden*) was surveyed and taxed after a term of exemption, commonly three to five years, sometimes much longer. Villages reclaimed land at their edges; lords drained and irrigated on a large scale; and merchants contracted with a lord to reclaim land at their own cost in return for holding it, which made them landlords of whole new villages of tenants. The arable of the country grew by more than a third in the seventeenth century (Hayami and Miyamoto 1988).

### Common rights and water

* Commons. A village, or several jointly, held hill and waste from which members took grass for fertiliser and fodder, fuel, thatch and timber (*iriai*). Only member households had the right, in amounts and on days the village fixed. Lords reserved the best timber forests for themselves and closed them (Totman 1989).
* Water. The right to water belonged to the land and was managed by the village and, for a shared canal or pond, by a league of the villages on it. The league fixed each village's share by the width of its intake or by hours of flow, set the date on which water was let in, appointed watchers, levied labour and money for dredging and repair in proportion to irrigated kokudaka, and in drought rationed water by turns, upstream first by custom. Disputes between leagues were among the commonest suits before the magistrates, and some ended in armed fights (Kelly 1982 describes the system in a northern plain).
* A village paid for its own dykes and channels; works beyond its means were the lord's, built with corvée from the villages that benefited.

### Town land

A castle town's land was of three kinds by the status of its holders.

* Samurai land. The lord granted each retainer a house lot with his stipend, sized and placed by rank. It paid no rent or tax, could not be sold or let, and went back to the lord when the retainer was dismissed or moved. The grant was to the office.
* Temple and shrine land, granted and tax-free, usually in a belt at the edge of the town.
* Townspeople's land, divided into wards. A ward (*chō*) was the two facing sides of a street between two cross streets, with a gate at each end, twenty to forty lots in all. A lot ran back from a frontage of 3 to 6 ken to a depth of 15 to 20, and its holder owned it: he could sell, pawn, bequeath and let it.

Owning a lot made a man a member of the ward, and that had two sides.

* Dues ran with the frontage. The lord's ground rent, where it was not remitted, the ward's labour duty and the ward's own expenses were all assessed by the ken of frontage (see Taxation and transfers). In Osaka, Kyoto and the old wards of Edo and of most castle towns the lord remitted the ground rent as a privilege granted at the founding.
* The ward controlled who joined it. A sale needed the consent of the other householders, entry in the ward's register and a fee to the ward, which ward codes set as a share of the price. The Kyoto code usually quoted, of 1585, set a tenth, with money for a feast besides; the level varied by ward, and no figure for Osaka was found. The codes also listed trades the ward would not admit, for noise, fire or reputation.

Tenants stood outside this.

* A householder who lived elsewhere put in an agent, who collected the rents, did the ward's duties in the owner's name and answered for the tenants.
* Ground tenants rented a lot and built on it; shop tenants rented a house on the street; back tenants rented a room in a row house built along an alley through the rear of the lot. A row-house unit was commonly 9 shaku by 2 ken, 2.7 m by 3.6 m. Rent was due monthly. The sketch starts a back room at 3 to 5 monme a month, 12 to 20% of a labourer's income (estimate, scaled down from Edo rents of around 1800; no series for the period was found).
* A tenant needed a guarantor, was entered in the ward's register under the landlord's name, paid nothing to the ward and had no voice in it.

In Osaka and Edo by the end of the century most residents of the merchant districts were tenants, and many lots belonged to absentees who held them as an investment. The tenure chain of the Imperial Rome sketch—owner, head tenant, sub-tenants—covers the form. What it does not cover is that membership of the governing body goes with ownership of a lot and that the body can refuse a buyer.

### Lordship

A lord held his domain from the shogun as a revocable grant. The shogun confirmed each lord's holding at every succession, and could move a lord to another domain, cut his kokudaka, or take the domain back for misrule, for failure to produce an heir, or for a breach of the rules on castles and marriages. Transfers and confiscations were frequent to the 1650s and still common under the fifth shogun, from 1680. When a lord moved, his retainers moved with him and the peasants stayed, so a castle town could lose and gain its whole samurai population in a year. For the ruleset the lord is an office held by a house, not an owner of the town.

## Taxation and transfers

For each levy the ruleset needs who gives what to whom, on what base, at what rate and when.

### The land tax

* What. The yearly tax (*nengu*) on registered land, by far the largest transfer in the economy.
* On what. The village's kokudaka. The lord's officer set the year's rate for the village, either by inspecting the standing crop and allowing for damage, or as a fixed rate agreed for a term of years. Inspection was the general rule in the period; Kaga fixed its villages' rates in the 1650s (Brown 1993), and the bakufu went over to fixed rates in the 1720s.
* Rate. The nominal standard was four parts to the lord and six to the cultivator, with five and five in harder domains. On the bakufu's own land the tax actually taken was nearer 30 to 35% of assessed yield in the later seventeenth century, and because real yields had risen above the assessment, a smaller share of the crop than that (Smith 1958). The sketch starts at 35% of assessed yield, with a range of 28 to 50 by lord.
* By whom. The village, as a body (*murauke*). The officer sent the village one bill for the year. The headman and the leading holders apportioned it among the holders by their assessed koku, collected it, made up any household's shortfall from the others, and delivered the whole. The lord dealt with no individual taxpayer and employed almost no collectors: a district of tens of thousands of koku was run by an intendant with a staff of a few dozen. It is the apportioned lump-sum levy of the High Medieval France sketch, with the difference that the sum is recomputed every year from an assessment and a rate.
* In what. Rice, delivered in bales of the lord's standard to his granary or the nearest landing, by the end of the year. Dry fields paid in silver or copper. In the Kinai and the west a third of the whole was commonly paid in silver at a price the lord set. A surcharge of a few per cent covered loss and the cost of collection.
* Arrears were carried against the village as a debt, and a household that could not pay pawned land or sent a child into service.

Smaller levies sat on the same base or beside it: dues on the produce of hill, river and sea; licence fees on brewers, oil pressers and other trades; and on bakufu land three small levies per hundred koku for the upkeep of post stations and granaries.

### Labour dues

* A village owed labour for the lord's works on rivers, dykes and roads, by its kokudaka, increasingly commuted to rice or silver.
* Villages near a highway owed men and horses to the nearest post station when its own were not enough (*sukegō*). The duty grew with the traffic, the bakufu fixed lists of assisting villages for each station in 1694, and it took men and horses in the farming season, at the fixed fare or less (Vaporis 1994).
* In the Kinai the bakufu levied the cost of work on the great rivers on all the land of the affected provinces, whoever its lord was.
* Carrying the tax rice to the landing (see Carriage).

### The stipend

A retainer's income was a share of the land tax, held in one of two forms.

* A fief. The retainer was assigned named villages whose assessed yield equalled his stipend and took their tax himself. This was the older form and survived for senior men.
* A granary stipend. The retainer drew rice from the lord's granary. By the late seventeenth century most retainers in most domains were paid this way, and so were the greater part of the shogun's own (Yamamura 1974). A survey of the domains made about 1690 is reported to show 39 of 243 still giving land fiefs (taken at second hand).

Either way the income was about 35 to 40% of the nominal figure: a 100-koku man received 35 to 40 koku of rice, about 5.5 t. Lower ranks were paid in bales outright, or in rations, one ration being 5 gō a day, 1.8 koku a year.

The granary paid after the harvest. The bakufu's rule was one payment in the tenth month, with advances in spring and summer that became regular: a quarter in the second month, a quarter in the fifth and the rest in the tenth, fixed as three instalments in 1723, part in rice and part in gold at a posted price. A household kept what it would eat and sold the rest to rice dealers; in Edo, agents at the granary gate collected the rice, sold it and lent against the instalments to come. The retainer's real income therefore moved with the price of rice against the prices of everything else, and he was commonly in debt to his agent by a year or more. Rice was cheap against other goods for most of the period (see Consumption per head), and the price of goods rose after 1695.

A lord short of money "borrowed" from his retainers by withholding part of their stipends, up to a half. The practice became general in the eighteenth century and had begun in the period.

### Dues in towns

* Ground rent to the lord, remitted in privileged wards.
* The ward's duty to the lord: labourers for the castle and the magistrates' works, by frontage, commuted to silver in the larger towns during the century; in Edo, the wards of each trade owed its service in kind, carpenters' wards carpentry and so on, until these too were commuted.
* The ward's own expenses, shared among householders by frontage: the pay of the clerk, the gatekeeper and the watchmen, the upkeep of gates, wells, drains, fire gear and the bridge if the ward had one, the festival, and gifts to officials. In Edo's records of the later eighteenth century this ran to a tenth and more of rental income; no figure for the period was found.
* Licence fees and, irregularly, forced contributions asked of rich merchants (*goyōkin*), mostly later.
* There was no tax on sales, no toll at the gate and no excise. Trade and urban wealth were almost untaxed, which is the largest single difference from the fiscal systems of the other three sketches, and the reason the lords stayed poor while the towns grew rich.

### What a lord owed the shogun

A lord paid the shogun no regular tax. He owed service, scaled to his official kokudaka:

* troops when called (see Military service);
* works the shogun assigned: building and repairing the shogun's castles, embanking rivers, rebuilding shrines and palaces after fires, at the lord's whole cost;
* guard duty at castles and gates and fire duty in Edo (see Fire);
* residence in Edo in alternate years.

### Alternate attendance

From 1635 for the outer lords and 1642 for all, every lord had to live in Edo in alternate years, and to keep his wife and heir there permanently (*sankin kōtai*). The outer lords changed over in the fourth month, half of them arriving as the other half left, and the hereditary vassals in other months; many lords of the plain around Edo alternated by the half-year.

* The Edo establishment. Each lord was granted land in Edo for a main compound near the castle, where he lived, a second for his heir and retired kin, and a third on the edge of the city, a retreat and a store and a refuge from fire. A compound was walled with long barracks in which the retainers on duty lived, mostly men without their families. Some retainers were stationed in Edo permanently and others came and went with the lord. A great lord's compounds held several thousand people; a small lord's, one or two hundred.
* The journey. A lord travelled with a retinue whose size showed his rank. The Maeda of Kaga went with 2,000 men and at times as many as 4,000, 480 km in twelve or thirteen days (Vaporis 2008). The bakufu's guideline of 1721, after the period, allowed a lord of 50,000 koku about 170 men and a lord of 100,000 about 240 (as usually quoted from Tsukahira 1966, and not checked); lords had been taking more.
* The cost. The domain accounts that survive, mostly from the eighteenth and nineteenth centuries, show the Edo establishment and the journey taking from half to three-quarters of a domain's money spending (Tsukahira 1966; Vaporis 2008). The sketch starts at 30 to 40% of a domain's whole income for a small Kinai lord with a short road, more for distant lords (estimate from those accounts).
* The flow. Tax rice left the domain for Osaka, became silver there, and was remitted to Edo by bill to be spent on goods and wages. The domain's own town saw the lord's spending only every other year. Edo, a city of a million, was built on this: something like half its people were samurai households, their servants and the lords' establishments.
* Post stations. The bakufu's five highways had stations every 5 to 12 km, each bound to keep a set number of porters and horses—100 of each on the Tōkaidō, 50 on the Nakasendō, 25 on the others—to carry official traffic at the fixed fare, and each with an inn reserved for lords and courtiers and ordinary inns. A station was a town with a duty: its households held their lots in return for the service, and the passing retinues were both its living and its burden (Vaporis 1994).

In the simulation's terms this is an actor that keeps a second establishment in another city, spends most of its income there, and moves between the two on a fixed schedule with part of its household. The itinerant household of the High Medieval France sketch and the visit of the Imperial Rome sketch cover the movement. Neither covers a standing establishment elsewhere to which income is remitted every year.

### Borrowing

* Lords borrowed from the merchants who sold their rice, on the security of the next crop, at 10 to 20% a year (estimate from the rates quoted in the general literature). The house of Kōnoike, brewers and shippers turned money-changers in the 1650s, was lending to dozens of domains by the end of the century. A lord could not be sued and could default; the lender's only remedy was to refuse the next loan. Saikaku (1688) treats lending to lords as the way great houses are ruined.
* Domain notes. From 1661, when Fukui issued them, domains put out paper notes denominated in silver and made them the only lawful money inside the domain, taking in coin in exchange (see Money).
* Among commoners, credit ran on pawned land, pawnshops, shop accounts settled twice a year, and mutual loan clubs.
* The official limit on interest and the law's reluctance to hear suits over money debts, which the bakufu declared from time to time it would not judge, belong mostly to the next century.

### Temples

Every household had to belong to a Buddhist temple, which certified each year that its members were not Christians (see Demography and health). The household paid its temple for funerals, memorial services and repairs, and could not easily change temples. A temple's income was those payments, the yield of any land it had been granted, and in the case of great temples and shrines the spending of pilgrims. The sketch starts a household's payments at 1 to 2% of its income (estimate). There is no tithe.

### Succession

A house passed to one heir with its holding, its lot or its stipend. No duty was charged on succession to a peasant holding or a town lot beyond the fee for entry in the registers. A samurai's heir had to be approved by the lord, and a lord's by the shogun; a house without an approved heir ended, and its stipend or domain reverted. The rule was eased in 1651 to allow adoption on the deathbed, after the dispossession of lords had filled the country with masterless men.

### Corporate actors and their offices

* The domain. Its head is the lord, by inheritance subject to the shogun's confirmation. Under him: a council of elders from the highest retainer houses; magistrates for the town, the countryside, finance, and temples and shrines; intendants over districts; keepers of the granary; and resident officers in Edo and Osaka. It receives the land tax, pays stipends, keeps the castle and the Edo establishment, and builds works. In deficit it sells rice early, borrows against the next crop, withholds stipends, issues notes, and asks merchants for contributions, in about that order.
* The bakufu. It stands to its own lands, about a quarter of the country by assessed yield with its bannermen's fiefs, as a lord, and holds Osaka, Kyoto, Nagasaki and the mines directly. In a city of its own the offices are a castle warden and two town magistrates who serve in alternate months. To the ruleset it is otherwise part of the outside world.
* The village. Its members are the registered holders. Its officers are the headman, often hereditary in one house and elsewhere chosen by the holders with the intendant's approval; two or more group heads; and, by the end of the period in many places, a representative of the ordinary holders who checked the accounts. It apportions and pays the land tax, keeps the registers, manages commons and water, and answers as a body for crimes and absconding. Households were also bound in groups of five that answered for one another.
* The irrigation league of several villages, with its own officers and levy.
* The ward. Its members are the owners of its lots. Its officers are elders or, in rotation by month, one of the householders; a hired clerk; and a gatekeeper. It keeps the register of residents, vouches for sales and leases, keeps the peace, the gate, the well and the fire gear, passes on the magistrates' edicts, and answers as a body. Its households are bound in groups of five.
* The town. It has no corporate existence. Above the wards stand a few town elders appointed by the lord from old merchant houses—three hereditary houses in Edo, a board of general elders for each of Osaka's three districts—who transmit orders downward and petitions upward. Osaka had about 600 wards, and Edo 933 in 1713.
* A temple, under its abbot, within its sect's hierarchy.
* An outcaste community, under its headman.
* A domain warehouse in Osaka, an establishment of the domain run by merchant agents on commission.
* A body of licensed dealers or a wholesalers' league, with monthly officers.
* A post station, with its hereditary station master and its quota.

No actor in a town held anything like the liberties of a chartered borough or commune. Self-government was real at the level of the ward and the village, and stopped there.

## Settlements and their growth

### Who decided

* The shogun. The rule of 1615 allowed a lord one castle and required permission for any building or repair of its walls, which made the castle town the one fortified seat of each domain and froze the number of such towns. The shogun also placed and moved the lords, named the post stations and the highways, held the great cities and the ports himself, and confined foreign trade to Nagasaki and to three lords who dealt with Korea, Ryukyu and the Ainu.
* The lord. He chose the site, usually on a river or a bay at the centre of his domain's plain, and laid the town out in zones by status. The castle and its moats stood in the middle. Around it came the lots of the senior retainers, then those of ordinary samurai, ranked outward by stipend. The townspeople's wards were laid along the highway, which the lord led through the town with deliberate bends. Foot soldiers' rows guarded the approaches. Temples were gathered into one or two districts at the edge, where their walled compounds served as outworks, and the outcaste quarter lay beyond. He assigned every samurai lot. He brought merchants and craftsmen from his previous seat or invited them from elsewhere with free lots and freedom from ground rent, and settled them by trade in wards that kept the names: carpenters' ward, smiths' ward, fish ward, rice ward.
* The town magistrate, the lord's officer, who governed the wards through the town elders, approved new wards, and after a fire replanned.
* The ward, which admitted or refused buyers and tenants and kept its own rules (see Town land).
* Householders, who filled the backs of their deep lots with storehouses and with row houses to let, which is where most of a growing town's people went.
* Villages at the town's edge, which let land along the roads to townspeople for houses and shops. In Kanazawa this fringe of town houses on village land, under the rural magistrates and outside the wards, grew through the century until the domain took it under the town administration (McClain 1982). In Edo the same thing was settled by transfer: in 1713, 259 wards that had grown up on land under the rural intendants were put under the town magistrates, bringing the city to 933, and the wards before temple gates followed in 1745.
* Developers. In Osaka the canals that made the western half of the city, Dōtonbori among them, were dug by merchants and by the leaders of the townspeople at their own cost, in return for the building land along them. The same was done for new land in the delta: Dōjima was laid out as wards in 1688 (McClain and Wakita 1999). Merchants who contracted to reclaim new fields founded villages (see Village land).
* Temples. A great temple's precinct and the wards before its gate lay under the magistrate of temples, outside the town magistrate's reach, which made them the place for theatres, stalls and unlicensed trades.

Most castle towns were founded between 1580 and 1620, so in the period the founding is over. What the player of this ruleset sees is a planned town outgrowing its plan: wards subdividing, the fringe spreading along the roads, samurai lots too large and merchant lots too crowded, and fire forcing the plan to be redrawn.

### Stages of standing

A settlement's standing was a bundle of duties and privileges that the lord or the shogun assigned. It was not bought by a community, as a charter was in the European sketches, and no settlement governed itself as a whole.

* Village. Registered by kokudaka, pays the land tax as a body, governs itself under its headman. It may not hold a market or keep shops beyond a list of necessities.
* Country town. In law still a village, taxed on its kokudaka and under the rural intendant, but with a licensed market on six days a month and merchants, brewers and craftsmen among its registered peasants. The Kinai was full of them, some of several thousand people.
* Post station. A village or a town on a highway with the duty of keeping the quota of men and horses and the privileges that paid for it: the monopoly of carriage on its stretch, the right to keep inns, often freedom from ground rent on the lots that bore the duty, and a claim on the assisting villages.
* Port or landing with a lord's granary and licensed shipping agents.
* Castle town. The lord's seat, with wards of townspeople under a town magistrate, ground rent remitted in the original wards, and the monopoly of the domain's trade.
* A city held by the bakufu—Osaka, Kyoto, Nagasaki, Sakai, Nara and others—under its own magistrates, with no resident lord.
* Edo, the shogun's seat.

Within a town the ward had standing of its own. The original wards held their lots free of ground rent and owed the old labour duty; wards added later paid ground rent; and the fringe on village land had neither the burdens nor the rights. A ward's grade set what its householders paid and whether they were townspeople in law.

Standing was lost as it was given. A domain reduced or abolished took its samurai with it and left the wards with a third of their custom; a lord's transfer replaced one body of retainers with another of a different size; a station on a road the traffic had left kept its duty and lost its living.

### Conflicting interests

* The castle town's privileged merchants against traders in the villages and country towns, who paid no ward dues and bought direct from growers.
* Post stations against the assisting villages over who carried the unpaid traffic, and stations against private carriers who undercut the relay.
* Householders against tenants. The ward spoke for the first, and the second were the majority in every large town.
* The lord against his retainers over the stipend, and both against the merchants who held their debts.
* Sellers of rice against eaters of rice. Lords and samurai gained from a high price and townspeople from a low one, and the government was on the sellers' side.
* Upstream against downstream villages over water, and villages against lords over the commons.
* The town magistrates, who wanted wide streets and firebreaks, against householders who lost frontage to them.
* Osaka's wholesalers against the domains, which tried to sell their products outside the wholesalers' channels.

## Military service

There was no war in the period. The last campaign was the suppression of the Shimabara rising in 1638. The military obligations remained as the frame of the whole order.

* A lord owed the shogun men, horses and arms by his official kokudaka. The schedule issued in 1633 asked 23 men of a bannerman of 1,000 koku. The fuller schedule usually quoted is a draft of 1649 that was never issued; it asks 5 men of a retainer of 200 koku and 235 of a lord of 10,000.
* A retainer owed his lord attendants in the same way, by his stipend: a man of 200 koku was to keep about five, including a spearman and a groom. They were hired by the year (see Terms of hire), and a retainer short of money kept fewer than the rule.
* In peace the obligation was met as guard duty at the castle and its gates, escort on the road to Edo, fire duty, policing, and service in the domain's offices. Most samurai held an office, in rotation, for a few days a month.
* Commoners had been disarmed in the 1580s and 1590s. Only samurai wore two swords. Villages kept guns for scaring animals, under licence.
* Order in a town was kept by the wards: gates shut at night, a watchman in a hut at each, and householders answerable for their tenants. The town magistrate of even a very large city had a staff of a few dozen officers and their hired men.

For the simulation, military service is a standing cost that the kokudaka sets: a household of attendants that each samurai household must keep, and a body of retainers the lord must keep whether or not his income covers them. Nothing in the period needs the recruitment or the campaign of the other sketches.

## Water and public works

### Irrigation and rivers

* Ponds, weirs and canals were the largest capital works of the countryside. The Kinai's were old and small: thousands of storage ponds, each serving a few villages. The great new works of the century were on the alluvial plains elsewhere, where lords diverted rivers and built trunk canals tens of kilometres long to open new fields.
* A lord built the trunk works with corvée and his own funds and maintained the main dykes; leagues of villages maintained the rest (see Common rights and water).
* Reclamation and the stripping of hillsides for fuel, timber and fertiliser silted the rivers and raised their beds, and floods grew worse. The bakufu's regulations of 1666 forbade the digging out of tree roots and cultivation on river banks and ordered the planting of bare slopes upstream (Totman 1989).
* The delta of the Yodo at Osaka was reworked in the 1680s under Kawamura Zuiken, who cut the Aji river and dredged the channels, at the bakufu's cost with labour hired in the city.

### Town water

* Edo. The city's low ground had brackish wells. The Kanda conduit of the 1590s and the Tamagawa canal, dug in 1653 and 1654 over 43 km from the Tama river, brought river water to the edge of the city, from where it ran under the streets in wooden and stone conduits to wells in the wards and the lords' compounds. Users paid for upkeep, samurai by kokudaka and wards by frontage (Hatano 1994). Four more conduits were added between 1659 and 1696.
* Kanazawa. A canal of 1632 carried water from the river above the town to the castle through a pressurised conduit under the moat, and fed the town's ditches on the way (McClain 1982).
* Osaka. Wells were poor, and drinking water was bought from sellers who brought it by boat from the river upstream. Drains ran along the rear boundary between back-to-back lots to the canals and were the wards' to keep clean.
* Baths. Few houses had one. Public bathhouses were a licensed trade and a large user of water and fuel.

The water network of the Imperial Rome sketch, with sources, channels, priority and fees, covers Edo. The reference town needs only wells, a river and ditches.

### Waste

Night soil was a good with a price (see Fertiliser). Farmers from villages within reach contracted with householders, and in a row house with the landlord or his agent, to empty the privies, and paid in vegetables or money. Ash, rags, waste paper, hair and scrap metal all had buyers. Rubbish that had none was carried at the ward's cost to assigned dumps and used to fill new land. The cities were for this reason cleaner than European ones of the time and their rivers less fouled (Hanley 1987). The trade in night soil is recorded mainly from the eighteenth century, when villages around Edo and Osaka petitioned against its rising price (Walthall 1988).

### Roads and bridges

* Highways were the bakufu's, maintained by the villages along them, with trees planted for shade, mileposts, and barriers at which travellers' papers were checked.
* Great rivers on the eastern highway were left unbridged, for defence it was said, and crossed by ferry or on porters' shoulders at a fixed fee.
* In Osaka twelve of about 150 bridges were the bakufu's. The wards and merchants that used the rest built and maintained them.

### Fire

Towns were built of wood, paper, straw mats and thatch or board roofs, heated by charcoal and lit by oil. Fire was the ordinary way a town was destroyed, and it shaped the plan.

* The Meireki fire. From 2 to 4 March 1657, in a dry north-west gale, three fires in succession burned about 60% of Edo's built-up area: the castle's keep and inner compounds, about 160 lords' compounds, some 800 bannermen's houses and more than 800 wards. Contemporary accounts put the dead at 37,000, at 68,000 and at more than 100,000 (Chūō Bōsai Kaigi 2004, which prefers the middle figure).
* Replanning. In rebuilding, the bakufu moved lords' compounds, temples and the licensed quarter out to the edge, widened the main streets, cleared open strips and embanked ones as firebreaks, built a bridge over the Sumida and opened the land beyond it, and gave each lord a suburban compound as a refuge. Later fires were followed by the same measures on a smaller scale in every town: a burnt district was the occasion to clear a firebreak and move a temple.
* Building rules. Tiled roofs and plastered walls resist fire, and thatch spreads it. After 1657 the bakufu ordered thatch plastered with earth, and in 1661 forbade new thatched houses and required board roofs. It also forbade tile on townspeople's houses, storehouses excepted, because falling tiles had killed in the fire, and it promoted tile and plaster only from 1720 (Chūō Bōsai Kaigi 2004; Coaldrake 1981). The plastered storehouse was the townsman's protection: goods and records went into it, its door was sealed with mud, and the house was left to burn.
* Brigades. Sixteen lords, in four groups, were ordered to keep fire companies in Edo from 1643. In 1658 the bakufu set up four standing companies under bannermen, each with officers and about a hundred hired firemen, and raised them to ten by 1662 and fifteen in 1695. Both existed to save the castle and the samurai districts. The wards were to turn out men themselves: a group of wards in 1658 fielded 167 hired labourers between them. The organised companies of townsmen date from 1718 to 1720 in Edo, and Osaka's wards were grouped for firefighting in 1697 (Chūō Bōsai Kaigi 2004).
* Method. Water was carried in buckets from wells and tubs kept at every door. A fire was stopped by pulling down the buildings in its path, which was the work of roofers and labourers with hooks and ladders. A firebreak is therefore a property of the plan, and the fire resolves, in the design's terms, as a local event whose spread depends on wind, roofing, the width of streets and how fast buildings downwind can be demolished.
* Season. Great fires came in the dry, windy months from December to March.
* Afterwards. The bakufu fed the burnt-out on rice gruel from its granaries, lent or granted money to lords, bannermen and wards for rebuilding—160,000 ryō to the wards in 1657—and set ceilings on craftsmen's wages and on the price of timber (Kelly 1994). Timber merchants with stocks in the mountains made their fortunes.
* Frequency. Edo had a fire that burned several wards in most winters. The sketch starts a ward's chance of burning in a year at 2 to 5% in a large city and 1 to 2% in the reference town (estimate; a count often quoted gives Edo 49 great fires between 1601 and 1867, against 9 in Kyoto and 6 in Osaka, beside many hundreds of lesser ones).

## Demography and health

### The registers

To enforce the ban on Christianity the bakufu required every household to be certified by a Buddhist temple. Between 1664 and 1671 it ordered all lords to compile a register of religious affiliation for every village and ward each year. A register lists each household, its head, each member's name, relation to the head, age and temple, and what changed since the last one: births, deaths, marriages, adoptions, and departures into service with the place and employer. Where runs of them survive they allow families to be reconstituted year by year, which is how the demography of the period is known (Hayami 1973; Hayami 2001). The ruleset's census is this register, taken yearly by the village and the ward.

The limits are these. Ages are counted with the year of birth as one. A child born and dead between two registers does not appear, so infant deaths are missed. Samurai are usually not included. Few runs begin before 1670, and the best known, from Suwa in the central mountains and from the plain around Nagoya, are not from the Kinai.

### Population

* The first count of commoners, in 1721, found 26.1 million. With samurai and the people the count left out, the total is usually put near 31 million (Hayami 2001).
* For 1600 the estimates run from 12 million to 17 million and more, so the growth of the seventeenth century was somewhere between two-thirds and two and a half times. The sketch takes the country at about 27 million in 1680 and growing at 0.4 to 0.8% a year (estimate between the two views). Growth stopped around 1720.
* The Kinai was the most densely settled region and its country people the most mobile: a large share of each village's young spent years in service in Osaka, Kyoto or a country town.

### Marriage, births and deaths

Starting values, from the village reconstitutions and mostly from the end of the period or after it:

- Age at first marriage for women: 17 to 20 in the north-east, 20 to 24 in central and western Japan, later for those who had been in service. For men: 25 to 30.
- Almost all heirs married. Many non-heirs did not, or married late.
- Completed families of 4 to 6 births for a woman who stayed married through her childbearing years (Hayami 1973 for Suwa).
- Infant deaths: about 200 per 1,000 births (estimate allowing for unregistered infant deaths).
- Life expectancy at birth: in the low or middle thirties (Hayami 2001; the figures for the earliest cohorts rest on few cases).
- Household size: see Households.

Deliberate limitation of families by abortion and infanticide is documented for the eighteenth century and its extent is disputed (Smith 1977; Hanley and Yamamura 1977). The period, with its growing population and breaking-up households, is before it mattered.

### Towns

Cities consumed people. Deaths exceeded births in the great cities, and their numbers were kept up and increased by migrants, most of them servants on yearly contracts who married late or went home (Hayami 2001). The servant share in Households is the measure of the inflow. Edo was also heavily male: the first count of its townspeople, in 1721, found 501,394, of whom 323,285 were men and boys, and the samurai half of the city was more male still. Osaka was more balanced.

### Disease

* There was no bubonic plague in Japan in this period and no typhus, the two great killers of the European sketches' towns. The barrier of the sea and the smallness of foreign trade kept them out (Jannetta 1987).
* Smallpox was always present in the cities and came round to the villages every few years. It was a disease of children and the largest single cause of death among them.
* Measles did not persist and arrived from abroad at intervals of twenty to thirty years, through Nagasaki. Each time it struck everyone born since the last epidemic. One fell in 1690 and 1691 (Jannetta 1987).
* Dysentery and other diseases of the gut peaked in late summer, and influenza and lung diseases in late winter.
* Beriberi, from a diet of polished rice, was noticed among samurai and townspeople in Edo from the end of the century. Its cause was unknown.

The epidemic by gateway of the Late Medieval England sketch fits measles exactly, and in this ruleset the gateway is a single port.

### Famine

A harvest failure killed by hunger and by the diseases that followed. The great famines of the Tokugawa period fall before and after the span: 1642 and 1643, and 1732 and 1733, when insects destroyed the rice of the west and the official count of deaths was 12,000 from more than two and a half million people in want. Inside the span the dearths were regional and are less well recorded in the works consulted: the Hokuriku around 1670, behind Kanazawa's relief station; the floods and failures of 1674 and 1675; 1680 to 1683; and the north-east in the first half of the 1690s, the worst of them, when cold destroyed the crop and northern domains reported deaths in the tens of thousands (their own figures, not checked). No famine of the period is known under the era name Kanbun as a single event. The ruleset should give the reference region shortage and high prices, not mass death, and keep mass death for cold-summer failures in the north.

## Numbers for plausibility and generation

These are starting values for the generator and for checks on a run. Most are estimates and say so.

- People and koku. A domain had roughly one person per koku of assessed yield. The sketch's rule of thumb is that a castle town held a tenth as many people as its domain had koku, and the counts support it only roughly: Kanazawa had 100,000 to 120,000 from a domain of over a million koku (McClain 1982), Okayama about 45,000 from 315,000 koku in 1707, and the castle towns of the Kinai and its edge were larger for their domains than that. Counts of townspeople alone, before samurai are added, give 4,744 for Akō in 1706, 8,415 for Akashi in 1683, 14,890 for Amagasaki in 1669 and 15,505 for Hikone in 1695 (from city histories, taken at second hand). The reference town of 5,000 to 8,000 people, the seat of a domain of about 50,000 koku with 50,000 to 60,000 people in 100 to 130 villages, is at the small end of that range.
- Urban share. About 10 to 15% of the population lived in towns of 3,000 and more, and more than that in the Kinai (Rozman 1973).
- The great cities. Osaka's townspeople numbered about 270,000 in 1665, 330,000 in 1689 and 360,000 in 1699 by the city's own counts, with few samurai besides. Kyoto had 350,000 to 400,000. Edo had about a million by 1700, half of them townspeople.
- Composition of a castle town. Samurai households with their servants made up from a third to more than half of the people (Rozman 1973). The sketch starts the reference town at 45% (estimate).
- Land in a castle town. Samurai lots took most of the area. In Edo about 1725, of some 70 km², samurai land was 66%, temple and shrine land 15% and townspeople's land 12.5%, so that half the people lived on an eighth of the land (Naitō Akira's figures, quoted at second hand). The sketch starts the reference town at 55 to 65% samurai, 20 to 25% townspeople and 10 to 15% temple land (estimate).
- Density. By the same author's reckoning the townspeople's wards of Edo held about 670 people a hectare, in one- and two-storey buildings, and the samurai districts about 170. The sketch starts the reference town's wards at 250 to 400 a hectare (estimate).
- Blocks and lots. Osaka's blocks were about 40 ken square and Edo's and Kyoto's about 60, divided into lots 3 to 6 ken wide and 15 to 20 deep, a ken being 1.8 to 2 m (see Units of measure). Osaka's east–west streets were 4.3 ken wide and its north–south streets 3.3. Edo's main streets were 4 to 8 ken wide after replanning (estimate), and alleys everywhere 3 to 6 shaku.
- A ward had 20 to 40 lots and, with tenants, 150 to 400 people.
- Samurai lots. About 300 m² for a retainer of under 100 koku, 600 to 1,000 m² at 100 to 300 koku, and several thousand at 1,000 koku and above (estimate from the lot schedules of several domains as reported in the general literature). A foot soldier's unit was 50 to 100 m² in a row.
- Villages. A Kinai village had 300 to 600 koku of assessed yield, 30 to 50 ha of arable, and 40 to 80 households, 250 to 450 people (estimate). The arable was about 0.1 ha a head.
- Holdings. Half a hectare to a hectare fed a household and paid its tax, against the 6 to 12 ha of a full holding in the Late Medieval England sketch.
- Servants. See Households.
- Occupations in the wards of the reference town, per 1,000 working people: 200 to 250 in building, 150 to 200 in food and drink, 100 to 150 in cloth and clothing, 100 in metal, wood and other crafts, 100 to 150 in trade and money, 200 to 250 in carriage and labour by the day (estimate; no occupational count of a small castle town in the period was found).
- Animals. A Kinai village kept an ox or a horse for every three to five households, for ploughing and carriage. There were no herds.

## What the mechanisms must express

These are the candidate mechanisms the sketch implies. The first group are those the High Medieval France and Late Medieval England sketches list, under their numbers and names, with what this ruleset does with each: uses it as it stands, uses it with new parameters, or does not need it. The second group are mechanisms named in the Imperial Rome sketch. The third are in none of the three. Each new one has a judgement of whether it looks general or specific. They are input to deriving the mechanism set, not decisions.

Listed in the High Medieval France and Late Medieval England sketches:

1. Calendar with movable feasts. Not sufficient. The year has twelve or thirteen lunar months, and no offset from a fixed date produces it. The calendar has to be data: a table of month starts, with terms and feasts stated as a month and day of the period's year. A rent due monthly then falls due thirteen times in some years.
2. Fast days and dietary substitution. No fast days. Substitution is needed in another form: a household moves between rice and cheaper grain as its income and the price change.
3. Money of account. Units of monme and kan, with the base unit a thousandth of a monme. A levy, a wage or a rent may also be stated in a good (see 45 and 46).
4. Share of harvest in kind, taken at the field. Used only between landlord and tenant. The land tax is not this, because it is charged on an assessment and not on the crop.
5. Fixed money due on a parcel. Ground rent on town lots, by the length of frontage, remitted by the grade of the ward.
6. Charge on a change of holder. The ward's fee on the sale of a lot. Adds a payee that is the community of holders, not a lord, and a condition that the community consents.
7. Monopoly facility with fee in kind. Not needed.
8. Labour levy. Village labour by assessed yield, the ward's labour by frontage, and the assisting villages' duty to a post station, whose size follows the traffic. All commutable.
9. Status of person with incidents. Adds a zone of residence by status, occupations closed to a status (a samurai may not farm or trade), a head through whom the status group's levies and orders pass, and monopolies reserved to a status (the outcastes' leather).
10. Apportioned lump-sum levy. The land tax paid by the village. Adds a sum recomputed each year as an assessment times a rate, a reduction by inspection of the year's crop, and payment in a good. The ward's expenses are the same mechanism with frontage as the key.
11. Per-load toll at a point. Not used. Barriers on the highways checked people, not goods.
12. Ad valorem tax on sales. Not used.
13. Farm of a revenue. Little used: the contractor who reclaims new fields and holds the village, and the merchant agent of a domain warehouse on commission.
14. Craft guild. Not in its European form. See 55.
15. Rente. Not as a perpetual charge. The period's form is the pawn of a parcel, in which the lender takes possession and the borrower stays as tenant until he redeems it.
16. Lease and share tenancy. Tenancy at about half the crop in kind, with the landlord paying the land tax.
17. Market regulation. The rule that a good must pass through a named market or body of dealers, as the castle town's monopoly and the wholesalers of a great city. No assize of the staple's retail price. Adds a ban on taking or selling a good, with a first and a last year, a jurisdiction and a level of enforcement (the Laws of Compassion). With that parameter the laws need no mechanism of their own.
18. Dearth response. Adds a restriction on an industrial use of the staple by cutting licensed quantities (brewing), a jurisdiction that closes its border, a remission that is part of the levy, and the opposite response when the price is low (see the price intervention below).
19. Alms. Small. Relief is the lord's.
20. Institutional household. Adds a lord's compound in another city, a warehouse compound, a relief station, and a licensed quarter.
21. Carriage monopoly. The post-station relay: a monopoly of carriage over one stretch of road, held in return for a duty to carry official traffic at a fixed fare. The shipping leagues of 1694.
22. Jurisdictional patchwork. Within a town, three kinds of land under three magistrates; a fringe of town houses on village land; temple precincts. In the Kinai, villages of many different lords lying intermixed.
23. Military levy. A standing obligation by assessment, with no campaign.
24. Compulsory purchase. The fixed fares at which official traffic is carried. Domain monopolies that buy a product at a set price are later.
25. Requisition. Post horses and porters, and the assisting villages.
26. Common right. Adds grass as an input to the crop, and water (see 53).
27. Social class. The legal cap on consumption applies by status and extends to the dwelling. Precedence and wealth have to be separate orderings.
28. Itinerant household. The lord's move between his town and Edo, on a fixed two-year cycle (see 47).
29. Foundation. The castle town laid out in zones by status with lots allotted by rank, and the new-field village founded by a contractor.
30. Grant of standing. Assigned from above, with a duty attached, and never bought by a community. Adds grades of ward within a town, and loss of standing by the removal of a lord.
31. Change of plot. Row houses built behind a street lot; conversion of village land at the edge to houses; clearance of a firebreak; a floor below which a holding may not be divided.
32. Customs duty. Not as a duty. The foreign gateway has a cap on the yearly value of trade, set at 6,000 kan of silver for Chinese ships and 3,000 for the Dutch in 1685, and a named body of buyers.
33. Public stockholding. Castle reserves and village granaries that lend at interest.
34. Endowed trust. Minor: temple funds lent at interest.
35. Bequest rule. One heir takes the whole, and a house without a son adopts.
36. Wage ceiling and compulsory service. Ceilings on building wages after a fire.
37. Rural industry by putting out. Cotton ginning, spinning and weaving, oil pressing and brewing in villages.
38. Land use of a rural unit. Rice, a second crop and cash crops, chosen yearly; and the addition of arable to a rural unit by reclamation at a capital cost with a tax holiday.
39. Labour withheld. Flight and collective petition existed and are not needed at the scale of the reference town.
40. Sale on credit. Shop accounts settled twice a year, and wholesalers' advances to producers.
41. Retaining fee. The stipend is one, hereditary and paid in a good (see 46).
42. Epidemic by gateway. Measles, through one port, at intervals of decades.
43. Droving. Not needed.

Named in the Imperial Rome sketch:

* Market interval. Markets on fixed days of the period's month, six times a month.
* Daylight hours. The same, with hours that are themselves a fixed fraction of daylight.
* Entitlement. A ration stipend is an entitlement by rank from a public stock, counted in days of one man's rice.
* Levy in kind and remittance. The land tax in rice, of which a part leaves the map for sale. In the Imperial Rome sketch the remitted sum disappears into the outside world. Here the proceeds return in part as money and in part are spent in a third place.
* Direct levy on an assessment. See 44.
* Price intervention. Adds a floor. The actor buys, or restricts supply, when the price of the staple falls below a threshold, because its own income is in that good.
* Obligatory spending by officers. The attendants a samurai must keep and the retinue a lord must travel with are spending obliged by rank.
* Tenure chain. Owner, agent and tenants of a town lot, with the difference in 51.
* Rural letting, works contract and concession. Used for tenancy, river works and reclamation.
* Water network. Needed for Edo. Its notion of a source with a capacity shared by priority is what 53 extends to irrigation.
* Carriage tariff by mode. Pack-horse, porter, river boat and coaster, with no cart, and a relay that reloads at each station.
* Building rules. Roofing and height allowed by status; street widths and firebreaks.
* Gateway seasons. The western circuit makes one voyage a year.
* Seasonal and local disease, and census. The yearly register, kept by each ward and village.
* Foundation by a plan with allotment by rank. The castle town is nearer to the Roman colony than to the French new town.
* Not needed: trade in persons, status transition by manumission, elections, benefaction and entry fees for office, recruitment and discharge.

In none of the other three sketches:

44. Assessment in a good. A number attached to a parcel, summed to a rural unit and to an actor, stated as a quantity of the staple, set by a survey and unchanged between surveys. It is the base of levies and labour dues, and it ranks actors and fixes their obligations. General in form: any cadastral or census valuation is one, and the others' fixed quotas are assessments that have lost their survey. The use of one number for tax and for rank looks specific.
45. Payment in a good by rule. A levy, a wage, a rent or a stipend due in a named good, or in a fixed proportion of good and money converted at a price an actor posts. General: the other sketches have levies in kind but pay wages and salaries in money.
46. Income in a good that must be sold. A household whose whole income arrives as a few large deliveries of the staple, of which it eats a part and sells the rest, so that its real income moves with one price. With it go agents who sell on the household's behalf and lend against deliveries to come. Looks general as a combination of 45, a stock release rule and credit; the question for the mechanism set is whether any new part is needed at all.
47. Standing establishment in another city. An actor obliged to keep a second household at a named place off the map or on it, to reside there on a schedule, to leave part of its family there, and to remit income to it. It moves demand from the town that produces the income to the city that houses the establishment. Specific as a rule. General as a parameter of where an actor's income is spent.
48. Sale of a levy in a distant market. An actor's stock, collected in one place, sold by an agent in another at that market's price, with the proceeds remitted. It needs the price in the reference town to follow the distant market's price less carriage. General, and close to how the design already treats a gateway; what is new is that the seller is a local actor and the proceeds come back.
49. Warehouse receipt. A transferable claim on stock held by another actor, which can be sold, pledged and issued ahead of the stock's arrival. Whether the simulation needs the claim as an object, or only its effect that stock in a warehouse has an owner other than the warehouse, is a question for the mechanism set. Trading in price differences without delivery changes no stock and is left out. Specific unless a later ruleset needs bills or paper.
50. More than one money. Gold, silver and copper at rates that moved, with different regions reckoning in different metals. The sketch fixes the rates. If a run should show a samurai paid in gold losing to a merchant reckoning in silver, or the effect of a recoinage, the money of account has to admit a second money with a rate that is data or a price. Notes issued by a local actor and current only within its jurisdiction are a further case. Late Roman and Song rulesets would raise the same question.
51. Community of holders with joint liability and control of entry. A corporate actor whose members are the holders of one kind of land in a bounded place, which apportions levies among them by a key, answers for all of them, keeps the register, and must consent to a transfer. The village and the ward are both of this kind, and the groups of five households are a smaller copy. General: the manorial vill, the parish and the Roman curia are partial cases, but none of the three sketches makes the neighbourhood a corporate actor inside the town.
52. Land by status of holder. Town land in classes that only one status may hold, one of them granted with an office, unsaleable, and resumed when the office ends. General as a restriction on who may hold a plot. The grant tied to office resembles the Imperial Rome sketch's allotment by rank, without ownership.
53. Water right of a rural unit. A share in a source of limited and variable capacity, which caps the unit's wet crop, with rationing by turn in a dry year and a league of units that maintains the works by levy. General for any irrigated ruleset.
54. Bought input to the staple crop, and more than one crop a year. A recipe for a rural unit in which yield rises with a purchased input, a parcel that carries two crops in a year, and a household waste that is a good with a price. General.
55. Licensed quantity held as a share. A fixed number of places, or a fixed quantity of an input, in a trade, each held as a transferable right, which an actor can scale down by decree. It covers brewing shares, bathhouses and, later, the chartered associations. General, and simpler than the craft guild.
56. Periodic redistribution. Reallotment of a community's arable among its members by lot at an interval. Specific to regions of this ruleset and to a few other societies.
57. Removable ruler. The local ruling actor holds by a revocable grant from the outside world, and its removal or transfer changes the town's population by status, its obligations and its standing. General where a ruleset has governors; specific in moving a whole status group with the ruler.
58. Fire as a planning constraint. Firebreaks and street widths that stop spread, firefighting by demolition, brigades owed by status, a fireproof store that saves a household's stock but not its house, and a rebuilding rule that redraws plots. The Imperial Rome sketch has building rules and fire, and the difference is one of degree. General.
59. Loan without remedy. Credit to an actor who cannot be compelled to pay, priced and rationed by the lender's power to refuse the next loan. Looks general for sovereign and lordly borrowing in any ruleset.

Three absences matter as much as the additions. There is no tax on trade of any kind, so the fiscal mechanisms that carry most of the weight in the other three sketches are idle and the land tax carries everything. There is no town government, so standing, liberties and their purchase mostly drop out. And there is no plague, so a town's deaths are steadier and the population's limit is food.

The evidence is weakest where the period is most distinctive. Wages, rents, the volume of the Osaka market and the make-up of a small castle town are all starting values taken from the eighteenth century or estimated, as the sections say, and the rice bill and the trade on the book are described from accounts of their later, legal form.

## Sources

Primary texts are cited by title and date. Japanese names are given family name first unless the work was published in a Western language under the other order.

- Bassino, Jean-Pascal, and Debin Ma. "Japanese Unskilled Wages in International Perspective, 1741–1913." Research in Economic History 23 (2005): 229–248.
- Bodart-Bailey, Beatrice M. The Dog Shogun: The Personality and Policies of Tokugawa Tsunayoshi. Honolulu: University of Hawai'i Press, 2006.
- Brown, Philip C. "The Mismeasure of Land: Land Surveying in the Tokugawa Period." Monumenta Nipponica 42, no. 2 (1987): 115–155.
- Brown, Philip C. Central Authority and Local Autonomy in the Formation of Early Modern Japan: The Case of Kaga Domain. Stanford: Stanford University Press, 1993.
- Brown, Philip C. Cultivating Commons: Joint Ownership of Arable Land in Early Modern Japan. Honolulu: University of Hawai'i Press, 2011.
- Chūō Bōsai Kaigi, Saigai Kyōkun no Keishō ni kansuru Senmon Chōsakai. 1657 Meireki no Edo taika hōkokusho. Tokyo: Cabinet Office, 2004.
- Coaldrake, William H. "Edo Architecture and Tokugawa Law." Monumenta Nipponica 36, no. 3 (1981): 235–284.
- Hanley, Susan B. "Urban Sanitation in Preindustrial Japan." Journal of Interdisciplinary History 18, no. 1 (1987): 1–26.
- Hanley, Susan B. Everyday Things in Premodern Japan: The Hidden Legacy of Material Culture. Berkeley: University of California Press, 1997.
- Hanley, Susan B., and Kozo Yamamura. Economic and Demographic Change in Preindustrial Japan, 1600–1868. Princeton: Princeton University Press, 1977.
- Hatano Jun. "Edo's Water Supply." In Edo and Paris: Urban Life and the State in the Early Modern Era, edited by James L. McClain, John M. Merriman and Ugawa Kaoru. Ithaca: Cornell University Press, 1994.
- Hauser, William B. Economic Institutional Change in Tokugawa Japan: Ōsaka and the Kinai Cotton Trade. Cambridge: Cambridge University Press, 1974.
- Hayami Akira. Kinsei nōson no rekishi jinkōgakuteki kenkyū: Shinshū Suwa chihō no shūmon aratamechō bunseki. Tokyo: Tōyō Keizai Shinpōsha, 1973.
- Hayami Akira. The Historical Demography of Pre-modern Japan. Tokyo: University of Tokyo Press, 2001.
- Hayami Akira and Miyamoto Matao, eds. Keizai shakai no seiritsu: 17–18 seiki. Nihon keizaishi 1. Tokyo: Iwanami Shoten, 1988.
- Howell, David L. Geographies of Identity in Nineteenth-Century Japan. Berkeley: University of California Press, 2005.
- Iwahashi Masaru. Kinsei Nihon bukkashi no kenkyū. Tokyo: Ōhara Shinseisha, 1981. The rice price series of its appendix table 1 were read in the transcription of the Global Price and Income History Group.
- Jannetta, Ann Bowman. Epidemics and Mortality in Early Modern Japan. Princeton: Princeton University Press, 1987.
- Kaempfer, Engelbert. Kaempfer's Japan: Tokugawa Culture Observed. Edited and translated by Beatrice M. Bodart-Bailey. Honolulu: University of Hawai'i Press, 1999. Kaempfer was in Japan from 1690 to 1692.
- Kelly, William W. Water Control in Tokugawa Japan: Irrigation Organization in a Japanese River Basin, 1600–1870. Ithaca: Cornell University China-Japan Program, 1982.
- Kelly, William W. "Incendiary Actions: Fires and Firefighting in the Shogun's Capital and the People's City." In Edo and Paris: Urban Life and the State in the Early Modern Era, edited by James L. McClain, John M. Merriman and Ugawa Kaoru. Ithaca: Cornell University Press, 1994.
- Kumon, Yuzuru. "The Labor Intensive Path: Wages, Incomes and the Work Year in Japan, 1610–1932." CIRJE Discussion Paper F-1154. Tokyo: University of Tokyo, 2020. Published in revised form as "The Labor-Intensive Path: Wages, Incomes, and the Work Year in Japan, 1610–1890." Journal of Economic History 82, no. 2 (2022): 368–402.
- Leupp, Gary P. Servants, Shophands, and Laborers in the Cities of Tokugawa Japan. Princeton: Princeton University Press, 1992.
- McClain, James L. Kanazawa: A Seventeenth-Century Japanese Castle Town. New Haven: Yale University Press, 1982.
- McClain, James L., and Wakita Osamu, eds. Osaka: The Merchants' Capital of Early Modern Japan. Ithaca: Cornell University Press, 1999.
- Miyazaki Yasusada. Nōgyō zensho. 1697.
- Nakai Nobuhiko and James L. McClain. "Commercial Change and Urban Growth in Early Modern Japan." In The Cambridge History of Japan, vol. 4, Early Modern Japan, edited by John Whitney Hall, 519–595. Cambridge: Cambridge University Press, 1991.
- Ōishi Shinzaburō. "'Shōtoku yonen Ōsaka ishutsunyū shōhin hyō' ni tsuite." Gakushūin Daigaku keizai ronshū 3, no. 1: 107–124.
- Rozman, Gilbert. Urban Networks in Ch'ing China and Tokugawa Japan. Princeton: Princeton University Press, 1973.
- Saikaku (Ihara Saikaku). Nippon eitaigura. 1688. Translated by G. W. Sargent as The Japanese Family Storehouse. Cambridge: Cambridge University Press, 1959.
- Saikaku (Ihara Saikaku). Seken munezan'yō. 1692. Translated by Masanori Takatsuka and David C. Stubbs as This Scheming World. Rutland: Tuttle, 1965.
- Saito, Osamu. "The Labor Market in Tokugawa Japan: Wage Differentials and the Real Wage Level, 1727–1830." Explorations in Economic History 15, no. 1 (1978): 84–100.
- Saitō Osamu. "Shōka hōkōnin to zatsugyōsha: kinsei toshi rōdō shijō ni okeru nijū kōzō no keisei." Keizai kenkyū 36, no. 3 (1985): 251–267.
- Schaede, Ulrike. "Forwards and Futures in Tokugawa-Period Japan: A New Perspective on the Dōjima Rice Market." Journal of Banking and Finance 13, nos. 4–5 (1989): 487–513.
- Shively, Donald H. "Sumptuary Regulation and Status in Early Tokugawa Japan." Harvard Journal of Asiatic Studies 25 (1964–65): 123–164.
- Smith, Thomas C. "The Land Tax in the Tokugawa Period." Journal of Asian Studies 18, no. 1 (1958): 3–19.
- Smith, Thomas C. The Agrarian Origins of Modern Japan. Stanford: Stanford University Press, 1959.
- Smith, Thomas C. Nakahara: Family Farming and Population in a Japanese Village, 1717–1830. Stanford: Stanford University Press, 1977.
- Suzuki Atsuko. "Edo koban rokujūme." Discussion Papers in Economics and Business 22-04-Rev.2. Toyonaka: Graduate School of Economics, Osaka University, 2023.
- Takatsuki Yasuo. The Dojima Rice Exchange: From Rice Trading to Index Futures Trading in Edo-Period Japan. Translated by Louisa Rubinfien. Tokyo: Japan Publishing Industry Foundation for Culture, 2022.
- Totman, Conrad. The Green Archipelago: Forestry in Preindustrial Japan. Berkeley: University of California Press, 1989.
- Totman, Conrad. Early Modern Japan. Berkeley: University of California Press, 1993.
- Tsuchihashi, Paul Yachita. Japanese Chronological Tables from 601 to 1872 A.D. Tokyo: Sophia University Press, 1952.
- Tsukahira, Toshio G. Feudal Control in Tokugawa Japan: The Sankin Kōtai System. Cambridge, MA: East Asian Research Center, Harvard University, 1966.
- Vaporis, Constantine Nomikos. Breaking Barriers: Travel and the State in Early Modern Japan. Cambridge, MA: Council on East Asian Studies, Harvard University, 1994.
- Vaporis, Constantine Nomikos. Tour of Duty: Samurai, Military Service in Edo, and the Culture of Early Modern Japan. Honolulu: University of Hawai'i Press, 2008.
- Walthall, Anne. "Village Networks: Sōdai and the Sale of Edo Nightsoil." Monumenta Nipponica 43, no. 3 (1988): 279–303.
- Yamamura, Kozo. A Study of Samurai Income and Entrepreneurship: Quantitative Analyses of Economic and Social Aspects of the Samurai in Tokugawa and Meiji Japan. Cambridge, MA: Harvard University Press, 1974.
