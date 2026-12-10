# Northern Song China: ruleset sketch

This is the untuned sketch of the Northern Song China ruleset. It states, in the simulation's terms, what the ruleset has to express about food supply, labour, tenure, taxation, and who shaped settlements and how they grew, so that the mechanism set can be derived from it and from the other ruleset sketches together (see "Rulesets" in the [design](../Design.md)). Numbers are starting values with ranges and sources, not calibrated values. Where a figure is an estimate rather than a reported one, the text says so and says how it was made. Where evidence from the Tang, the Southern Song or a later dynasty is borrowed, the text says that too.

The period differs from those of the [Imperial Rome](imperial-rome.md), [High Medieval France](high-medieval-france.md) and [Late Medieval England](late-medieval-england.md) sketches in who takes the surplus. There are no lords. A salaried bureaucracy, recruited largely by examination and posted away from home, taxes land twice a year, drafts or hires the labour that government needs, lends seed money at interest, and holds monopolies of salt, tea and alcohol; the largest thing it pays for is a standing army. The sketch spends most of its length where that differs from the other three.

Primary texts are cited by title and chapter (juan): Song shi 174 is chapter 174 of the official history of the dynasty, compiled in 1343–45 from Song court records. They were read in the transcriptions on Chinese Wikisource, which are not critical editions. Modern works are cited by author and year and listed under Sources. A figure taken from a modern work through a summary, a review or a reference work, and not from the work's own pages, is marked "at second hand". Chinese terms are in pinyin without tone marks, with characters at first mention where the romanisation is ambiguous.

## Scope

### Period

The ruleset covers 1069 to 1125, and is calibrated on Kaifeng and its region in about 1080.

* It begins with the New Policies. Wang Anshi became a councillor of the emperor Shenzong in 1069, and between then and 1076 the court enacted the measures this sketch has to place: state loans to farmers (the Green Sprouts law, 1069), a militia of registered households (baojia, 1070), a tax in place of drafted service (the Hired Service law, 1071), a land survey (1072), and state trading in the capital (1072).
* The period holds both fiscal regimes. The New Policies were in force from 1069 to 1085, were repealed from 1086 to 1093 under the regency that followed Shenzong's death, and were restored from 1094 until the end. So the ruleset treats each policy as a setting that a scenario switches on or off, and the sources record what changed each time.
* The fiscal evidence is densest around 1080. The receipts of the land tax and the quota of every commercial-tax station survive for 1077, the militia rolls for 1076, the output of the mints for about 1080, and the households of every prefecture in a gazetteer of 1080, the Yuanfeng jiuyu zhi. Shen Kuo's Mengxi bitan, written about 1088 by an official who had run the finance commission, gives measures, canal locks and the arithmetic of army supply. The court chronicle Xu Zizhi tongjian changbian (the Changbian below) covers the years to 1100 almost day by day, with gaps.
* The evidence for the capital as a place is later. Meng Yuanlao's Dongjing meng Hua lu, with a preface of 1147, describes the streets, markets, festivals and trades of Kaifeng as its author knew them between about 1103 and 1125, and the handscroll Qingming shanghe tu, attributed to Zhang Zeduan and usually dated to the early twelfth century, shows a canal, a bridge, a city gate and the streets inside it. The state building manual Yingzao fashi was issued in 1103. The Kaifeng of this sketch joins the fiscal figures of about 1080 to the city of about 1110, and says which is which.
* It ends before the Jurchen conquest. The Jin armies invaded late in 1125, besieged Kaifeng in 1126 and took it early in 1127. The court that re-formed in the south kept most of the institutions, but it had lost the northern plain, the capital and the canal that fed it, and needs a ruleset of its own.

The period is one of growth. Registered households rose from 14.85 million in 1080 (the Zhongshu beidui of that year, quoted in Wenxian tongkao 11) to 20.26 million in 1102 (Song shi 85, which also records a total of 20.88 million), and the lower Yangzi, Fujian and Sichuan filled faster than the north. The ruleset's defaults describe a country with a large and growing commercial economy, land freely bought and sold, about a third of rural households without land of their own, and a state that drew more of its money income from monopolies and trade than from the land tax.

Money was stable until the last two decades. From 1103 the minister Cai Jing issued coins of ten times the face value of the ordinary coin and coins alloyed with tin, and prices in Kaifeng rose well above their level of 1080 (see Money). The ruleset's money is the coinage of about 1080.

### Region and scales

The ruleset's scope is the territory the Song governed: the North China plain south of the Liao frontier, the loess country of the north-west facing the Tangut state of Xi Xia, the Yangzi valley, the south-east coast, Sichuan and the far south. Its goods, economy, tenures, levies and obligations are general systems with parameters, and regional forms are variants of them: dry farming of wheat and millet in the north and wet rice in the south, bronze coin in most circuits and iron coin in a few, a different salt regime in each salt-producing region.

Its calibration region is Kaifeng and the country that fed it. That is the capital prefecture and the plain around it within reach of a cart; the corridor of the Bian Canal, which ran about 600 km south-east from Kaifeng through Yingtian (the Southern Capital, modern Shangqiu), Suzhou (宿州) and Sizhou to the Huai River; and, beyond the Huai, the six circuits of the south-east that sent the capital its grain by that canal. The starting values come from there, and its institutions are the worked examples.

The Song governed through a fixed hierarchy of places, and a place's rank was the offices the state kept in it (see Settlements and their growth). The kinds of place the ruleset covers, each with an example:

- the capital, a city of about a million: Kaifeng, also called Dongjing, the Eastern Capital;
- a great regional city of one to several hundred thousand, the seat of a circuit's officials and often a port or canal junction: Hangzhou, Suzhou (蘇州), Chengdu, Yangzhou, Guangzhou;
- a prefectural seat of 10,000 to 50,000, with a prefect, a vice-prefect, a garrison and the prefecture's granaries and treasury;
- a county seat of a few thousand to 15,000, the reference town below;
- a market town (zhen 鎮), a place without a magistrate where the state kept a tax station and a supervising official, and which could be larger than its county seat;
- a rural market, held every few days at a crossroads, a ferry or a temple, with a few shops and a wine franchise;
- a village of 10 to 100 households;
- a place made by a state industry: a salt works, a mint or iron works under a directorate (jian 監), a tea-buying station;
- a fort and its settlement on the north-western frontier (see Military service);
- a seaport with a Maritime Trade Office: Guangzhou, Hangzhou, Mingzhou, and from 1087 Quanzhou.

Whether a place has a wall, a school, a garrison, a monastery of note, a lock or a bridge is a fact about that place, set in its scenario. The ruleset is exercised at two scales.

* The reference town is one worked combination: a county seat on the Bian Canal in the capital region, of about 1,200 households and 6,000 people inside its wall and in the suburb along the canal, within a range of 3,000 to 10,000 (estimate; see Numbers for plausibility and generation). It has the magistrate's compound, a commercial-tax station, a state wine office, a granary, a county school with its temple of Confucius, a Buddhist monastery and a Daoist temple, a post station, a detachment of soldiers under the county sheriff, a bridge or ferry, and a main street lined with shops from the gate to the landing. Chenliu, Yongqiu and Xiangyi, counties of Kaifeng prefecture on the canal, are examples of the type, but the reference town is generic and borrows no specific facts from them.
* The large city is Kaifeng, at a starting population of about 1,000,000 with its suburbs, within a range of 800,000 to 1,400,000 (see Numbers for plausibility and generation). That is the design's supported maximum, so Kaifeng is a runnable example, as Rome is in the Imperial Rome sketch. Its outer wall was about 29 km round and enclosed about 53 km², a rectangle a little over 7 km on a side (from reports of the excavations, at second hand), which fits the design's city plane.

A county seat is the reference town, and not a prefectural seat or a southern city, for three reasons. It is the smallest place that holds the whole set of the state's local organs, so one small town exercises the tax, the monopolies, the granary and the service system together. It stands on the grain route, so the canal's traffic, locks and hauliers pass through it. And it shares the capital's hinterland, so the two scales use the same prices.

The evidence for such a town is thinner than for the capital, and the sketch says so where it matters. No northern county seat of the period has been excavated as a whole or described street by street. The best descriptions of middling towns are southern and later: the local gazetteers of the Southern Song, and the stone map of Suzhou cut in 1229. The Qingming scroll is the best picture of a canal-side suburb, and Hansen (1996) has argued that it shows an idealised city and not Kaifeng in particular, which makes it more useful for a generic town, not less.

Each section below gives the general form first, with the reference town and Kaifeng as worked examples, and marks what applies only to a large city.

### Calendar

The ruleset's dates are historical dates expressed in the modern (Gregorian) calendar, with 24 equal hours a day and the year beginning on 1 January. Simulated years are years of the period. The period's own calendar was lunisolar, and it differs from the calendars of the other sketches in a way the ruleset has to handle: there is no fixed offset between it and the modern calendar.

* A month began on the day of the new moon and had 29 or 30 days. Twelve months make about 354 days, so a thirteenth, intercalary month was added in seven years out of nineteen, after whichever month the astronomers' rule required. A year therefore had 353 to 355 days or 383 to 385.
* The first day of the year fell between about 21 January and 20 February in modern dates. Any date fixed by the moon, such as the fifteenth day of the first month, moves through a window of about thirty days against the sun from one year to the next.
* The solar year was tracked separately by twenty-four solar terms (jieqi 節氣) of about fifteen days each, such as Clear and Bright (Qingming, about 5 April), Grain in Ear (about 6 June) and Frost's Descent (about 23 October). Farm work followed the solar terms; festivals, tax terms and paydays followed the months.
* The court's astronomers issued the calendar each year, and it was a state monopoly to print it.

So the ruleset carries a table giving, for each year from 1069 to 1125, the modern date on which each month began and which month was intercalary, taken from the published concordances of the Chinese and Western calendars. Every festival and term is stated as a month and day of the period's calendar and placed by the table. For a run that continues past the table, months are generated by rule: mean lunations of 29.53 days, with an intercalary month inserted whenever a month would contain no mid-point solar term. Solar terms and day length are computed from the date and the town's latitude. At Kaifeng, 34.8° N, daylight is about 14½ hours at the summer solstice and 9¾ at the winter solstice (computed).

Festivals that matter, with their dates in the period's calendar:

- New Year, the first day of the first month, when shops shut for several days and, in Kaifeng, the ban on gambling in the streets was lifted for three;
- the Lantern Festival, the fifteenth of the first month, for which Kaifeng's streets were lit for five nights;
- Cold Food and Qingming, fixed by the sun at 105 days after the winter solstice, about 4 to 6 April, when families swept their graves outside the walls;
- the Buddha's birthday, the eighth of the fourth month; Duanwu, the fifth of the fifth; the seventh of the seventh; the Ghost Festival, the fifteenth of the seventh; Mid-Autumn, the fifteenth of the eighth; the Double Ninth, the ninth of the ninth;
- the winter solstice, about 22 December, which ranked with New Year;
- the emperor's birthday, a parameter of the reign;
- the feast of the town's own temples, a parameter of the town.

Nothing in the calendar forbade ordinary people to work on a set day. There was no week and no sabbath. Officials rested one day in ten, on the tenth, twentieth and last day of each month, and had festival leave besides: 76 days a year by a list of the 1080s, with seven days each at New Year, the Lantern Festival, Cold Food and the winter solstice (Pang Yuanying, Wenchang zalu 1). Shops, markets and workshops opened every day, and day labourers were hired by the day all year. The days a person works are a result of the simulation, as in the other sketches; the calendar supplies only the few days at New Year, the Lantern Festival, Cold Food and the winter solstice on which most work stopped. The sketch starts at ten such days a year (estimate).

Nor were there fast days of the Latin kind. Buddhist lay people kept vegetarian days, and the state forbade the slaughter of animals on imperial birthdays and during prayers for rain. The ruleset does not need the other sketches' rule that moves demand from meat to fish on marked days; a ban on slaughter for a few days is a closure of the butchers' establishments.

The fiscal year followed the harvests:

- The summer tax was collected from about the middle of the fifth month to the end of the seventh, after the wheat harvest and the silk, and the autumn tax from the ninth month to the twelfth, after the millet and the rice (see The two-tax).
- Green Sprouts loans went out in the first month and the fifth and came back with the two taxes; service money was paid with them too.
- Officials and soldiers were paid by the month.
- Every third year, at the winter solstice, the emperor sacrificed to Heaven at the altar south of the capital and gave gifts to every official and soldier (see The state's revenues and spending). The household registers were revised every third year, and from 1066 the examinations were held every third year.

The farm year, in modern dates. In the north, around Kaifeng:

- Winter wheat sown from late September through October and harvested from late May to mid June.
- Millet sown in April and May and harvested in September.
- Soybeans sown after the wheat and harvested in October.
- Silkworms reared in April and May.
- The hunger gap in March to May, before the wheat, which the period called the time "when the green and the yellow do not meet".

In the lower Yangzi:

- Rice sown in seedbeds in April, transplanted in May and June and harvested from late August, for the early varieties, to October.
- Wheat or barley sown on some of the drained rice fields in November and harvested in May (see Land and cropping).
- Tea picked from late March to May.
- The hunger gap in April to June.

The trading year:

- Cities had markets every day, and in Kaifeng at night as well (see Markets). The great monastery of Xiangguo si in Kaifeng opened its courts to traders five times a month.
- Rural markets met every few days, on days of the month or of the sixty-day cycle fixed by custom, with neighbouring markets on different days.
- The Bian Canal took its water from the Yellow River and was shut each winter, when the river fell and froze: in 1078 it carried boats for "barely two hundred days" a year (Song shi 94). In 1079 a new channel fed it from the clearer Luo River, after which it ran in all four seasons in principle, though from 1087 it was again closed in deep winter (Song shi 94). A grain boat made four round trips a year from the transfer granaries on the Huai and the Yangzi (Song shi 175). In the simulation the canal is a gateway whose capacity changes with the season.
- Seagoing ships sailed with the monsoon, leaving the southern ports in winter and returning in summer.

Reading sources:

- Years are given by reign period and year: Xining 10 is the tenth year of the Xining period, most of which fell in 1077. The reign periods of the ruleset's span are Xining (1068–1077), Yuanfeng (1078–1085), Yuanyou (1086–1094), Shaosheng (1094–1098), Yuanfu (1098–1100), Jianzhong Jingguo (1101), Chongning (1102–1106), Daguan (1107–1110), Zhenghe (1111–1118), Chonghe (1118–1119) and Xuanhe (1119–1125). A year of the period's calendar ends in January or February of the following Western year, so an event of the twelfth month usually belongs to the next modern year.
- Months are numbered, with an intercalary month named for the month it follows. Days are given by number or by their place in a cycle of sixty.
- Concordances give the Julian date. To convert a Julian date to the modern calendar, add six days for dates to 28 February 1100 and seven days from 1 March 1100.
- The day was divided into twelve double hours and into a hundred equal parts, and the night into five watches whose length changed with the season. Cities kept time by water clocks and announced it by drum and bell.

### Money

The Song money was a cast bronze coin with a square hole, the wen or cash. It had no multiples except the larger coins noted below. Coins were threaded on strings, and sums were reckoned in two units of account: the hundred (bai, or mo 陌) and the string of ten hundreds (guan or min), nominally 1,000 coins.

The complication is the short string. A "hundred" in account was fewer than a hundred coins, and how many fewer depended on who was counting.

* In the state's accounts and payments a hundred was 77 coins, a convention of the tenth century that the Song made general: "it was decreed that everywhere 77 coins should be used as a hundred" (Song shi 180, following an entry of 977; the year of the decree is not stated). A string of account in a state source is therefore 770 coins. Sources mark such sums sheng (省), "official", and full-count sums zu (足).
* Markets used their own counts. In Kaifeng, "the official count is 77; the streets and markets commonly use 75; fish, meat and vegetables 72; gold and silver 74; pearls, the hiring of maidservants and the buying of insects 68; writing 56; each trade has its own longer or shorter count" (Dongjing meng Hua lu 3).

The ruleset's money of account is the bronze coin of about 1080, and its unit of account is the official string. The simulation holds all money as a whole number of the ruleset's base unit, one hundredth of a coin: a coin is 100 units, an official hundred 7,700, an official string 77,000, and a full string of 1,000 coins 100,000. The base unit is defined on the coin and not on the hundred, so that every short count converts exactly. Prices are held finer than the base unit, in fixed point. The simulation does not model coins.

In this sketch "strings" are official strings, as the state's sources give them, and convert at 770 coins. Small sums in wen are taken as coins unless the source marks them as official count. Many sources do not say which they mean, which adds an uncertainty of up to 23% to any single price.

For reading sources:

- A thousand coins were cast from 3 jin 10 liang of copper, 1 jin 8 liang of lead and 8 liang of tin, and weighed 5 jin, about 3.2 kg (Song shi 180). A labourer's monthly earnings in coin weighed about 10 kg. Large payments were therefore made in silk, in silver by weight, and in paper.
- The mints were at their peak. A handbook of 1080 gives 26 mints: 17 bronze mints casting 5,060,000 strings a year and 9 iron mints casting 889,234 (Bi Zhongyan, Zhongshu beidui, quoted in Wenxian tongkao 9). Whether those strings are of 770 or 1,000 coins is not stated. Contemporaries still complained of a shortage of coin.
- Coins of twice the face value circulated from the 1070s. In 1103 the state began casting coins of ten times the face value and coins alloyed with tin, first in Shaanxi (Song shi 180). They were counterfeited on a large scale and cut to three times face value in 1109. The ruleset does not model them: its money is the coinage of about 1080 throughout, as the High Medieval France sketch's is the coinage before Philip IV's debasements.
- Iron coin replaced bronze in the four circuits of Sichuan, and circulated beside bronze in Shaanxi and Hedong (Wenxian tongkao 9). Its rate against bronze was set by decree and moved: ten to one in early Sichuan, 1,500 iron coins for 1,000 bronze in the 1070s and 1080s, and 2,500 by the mid-1090s (Song shi 180). The zones were kept apart on purpose, to stop bronze draining across the frontier.
- Paper money began in Sichuan, where a string of iron coin was too heavy to carry. Sixteen rich houses of Chengdu issued notes called jiaozi; the state took the business over in 1023–24 (date at second hand). A note was for one string, and an issue ran for a term of three years by Chinese reckoning, after which it was exchanged for the next. The quota for a term was 1,256,340 strings against a reserve of 360,000 (Song shi 181). Under Huizong the state issued more than twenty times that quota, and a one-string note fell to a hundred coins and less (Song shi 181). The notes were renamed qianyin in 1107.

A ruleset has one money. A scenario set in Sichuan needs a variant whose money is the iron coin and its notes, and trade between the two zones passes through the outside world at the rate of the day. What the paper and the mints raise for the mechanism set is that here an actor inside the system could make money (see What the mechanisms must express).

Silver and silk were not moneys of account. They are goods, which the state took in tax and paid out in salaries, gifts and tribute at official valuations.

### Units of measure

Song measures were set by the state, and the standard vessels and weights were issued to the prefectures, but the measures of different offices and regions differed, and modern estimates of the standards differ by several per cent. The ruleset stores and states every quantity in SI units, and uses the values below to convert figures from sources. The values for the sheng, the jin and the chi are those of current reference summaries, taken at second hand.

- Capacity: 1 shi (石, also read dan; some sources write hu) = 10 dou = 100 sheng. The sheng is about 0.67 litre, so a shi is about 67 litres.
- Grain by weight. Shen Kuo records that the shi was also a weight, fixed at 92½ jin, the weight of a shi of husked rice (Mengxi bitan 3). That is about 58.6 kg. The sketch reckons a shi of rice at 59 kg, and from the same volume and modern bulk densities a shi of paddy at about 38 kg, of wheat about 51 kg, of millet in the husk about 42 kg and of soybeans about 49 kg (estimates).
- Weight: 1 jin = 16 liang, about 633 g; the liang about 40 g.
- Length: 1 chi, about 31.2 cm; 1 bu (pace) = 5 chi, about 1.56 m; 1 zhang = 10 chi, about 3.12 m; 1 li = 360 bu, about 560 m.
- Area: 1 mu = 240 square bu, about 584 m² or 0.058 ha; 1 qing = 100 mu, about 5.8 ha. The land survey law's own arithmetic confirms the 240: a square of 1,000 bu a side is given as 41 qing 66 mu 160 bu (Song shi 174).
- Cloth: the bolt (pi). The tax bolt of plain silk is commonly given as 42 chi long, a little over 2 chi wide and 12 liang in weight, about 13 m by 0.65 m, 8.5 m² and 0.47 kg (from memory of the regulation, not checked for this sketch).
- Fodder and fascines: the bundle (shu). Its weight is not established here.
- Buildings: the bay (jian), the space between four columns, in which houses were counted, let and taxed. The sketch takes a commoner's bay as 3 to 4 m wide and 4 to 6 m deep, 12 to 24 m² (estimate).
- Work: the gong, one worker's standard day, in which the building manual Yingzao fashi states the labour of every task.
- State accounts add unlike things. The land tax of 1077 is totalled as "52,011,029 strings, shi, bolts, jin, liang" and so on (Wenxian tongkao 4). Such a total is a count of units, not a sum of money.

The ruleset's units for each good are given in the next section.

## Goods

The simulation tracks a good only if a household, an establishment or a levy treats it differently from the goods around it. The goods serve a town anywhere in the Song territory. Where a good matters only in some regions, its entry says which; a town elsewhere has little or none of it, or imports it through the outside world. Each good has the unit the ruleset stores it in and, where sources measured it differently, the measure to convert from. Several goods are on the list because the state taxed them in kind or monopolised their sale, which is what makes a household or an establishment treat them differently.

Grain and staple foods:

- wheat and barley, as one good, the sources' mai (kg; sources measure grain by the shi, see Units of measure), the winter crop of the north and the grain of the summer tax there;
- millet (kg), foxtail and broomcorn millet, the main grain of the northern autumn tax and of army rations in the north;
- paddy (kg), rice in the husk, the form in which rice is stored on the farm and in the relief granaries, since it keeps better;
- rice (kg), husked, the form in which it was taxed, shipped to the capital, issued as rations and sold;
- soybeans and other pulses, as one good (kg), a tax grain in the north, the fodder of horses, and the material of bean sauce;
- wheat flour (kg), ground at water mills and animal mills, some of them the state's;
- wheaten foods (kg): steamed buns, baked and fried cakes, and noodles, sold from shops and stalls in every town. They fill the place of bread in the other sketches, but only for part of the diet: rice and millet were boiled at home and never sold as a baked staple;
- cooked food (kg), the dishes of cookshops, noodle shops and street vendors. Dongjing meng Hua lu describes a capital in which many households of traders bought their meals and kept no kitchen, so in a large city the ruleset treats cooked food as a good households buy in place of raw food and fuel.

Other food:

- vegetables and fruit, as one good (kg);
- meat (kg), pork above all for ordinary households, with mutton the meat of the palace and the rich. Pigs were driven into Kaifeng each evening through one southern gate in herds that Dongjing meng Hua lu (2) puts at ten thousand;
- fresh fish (kg), brought into Kaifeng each morning from the rivers and ponds around it;
- preserved fish and meat, as one good (kg), salted and dried, much of it from the south-east coast;
- bean sauce, pickles and vinegar, as one good (kg), the everyday relish. Soldiers' pay included an allowance for sauce and vegetables;
- oil (litre), pressed from sesame, hemp seed and rape, for cooking and for lamps;
- salt (kg), made by evaporating sea water on the coasts of Huainan, Liangzhe and Fujian, from the salt lake of Xiezhou in the north, and from brine wells in Sichuan. It was a state monopoly everywhere, in a different form in each region (see The monopolies);
- sugar and honey, as one good (kg), cane sugar being a product of Sichuan, Fujian and the far south;
- tea (kg), grown in the hills south of the Huai and in Sichuan, sold as pressed cakes and as loose leaf, and drunk daily by all classes. The state monopolised or licensed its trade (see The monopolies).

Drink:

- alcohol (litre), a fermented drink of glutinous rice or millet, made with a ferment and usually drunk warm. The sources call it jiu, often translated as wine. The state monopolised its making and sale (see The monopolies);
- ferment (kg), the cakes of mould-grown grain (qu 麴) that turn cooked grain into alcohol. It is a good of its own because in the capitals the state monopolised the ferment and left the brewing to licensed houses.

Fuel and light:

- firewood (kg);
- charcoal (kg);
- coal (kg), mined in Hedong, Hebei and Shaanxi and north of the Yellow River opposite Kaifeng. In the last decades of the period it was the capital's ordinary fuel. Zhuang Chuo, writing after the fall of the north, remembered a capital whose households "all relied on coal, and not one burned firewood" (Jile bian 2), which is an exaggeration with a real change behind it (Hartwell 1967);
- candles (kg), of wax and tallow.

Water:

- water (litre), as in the other sketches: a well, a canal or a spring has a capacity in cubic metres a day, and households draw from it up to that capacity.

Building and river works:

- timber (m³), much of the capital's floated down the Wei and Yellow Rivers from the mountains of the north-west, and taxed in kind at the state's timber yards;
- bamboo (kg), for scaffolding, matting, baskets, rope, pipes and the hawsers of canal boats;
- fired brick (piece; by the thousand);
- roof tile (piece; by the thousand);
- lime (kg);
- stone (m³);
- thatch and reed matting, as one good (kg), the roofing and walling of the poor;
- lacquer and lacquer ware, as one good (kg);
- fascine material (kg): brushwood, reeds and straw, bound into the great rolls with which the dykes of the Yellow River were built and breaches closed. It was levied from the river prefectures in tens of millions of bundles, and is a good because that levy and those works are among the largest transfers in the north (see Water and public works).

Cloth and clothing:

- silk thread and silk floss, as one good (kg), reeled from cocoons in farm households. Floss padded winter clothing, and both were tax goods;
- plain silk cloth (m²; by the bolt, see Units of measure), the tabby the sources call juan. It was the chief cloth of the summer tax, part of every soldier's and official's pay, the form of the yearly payments to the Liao and Xi Xia, and a store of value that passed almost as money;
- fine silks (m²): gauzes, damasks and brocades, woven in state workshops and in the specialist weaving households of Sichuan, the north and the lower Yangzi;
- hemp and ramie fibre, as one good (kg);
- hemp and ramie cloth, as one good (m²), the sources' bu, the ordinary cloth of working people and a tax good where silk was not made. Cotton was grown only in the far south and is not tracked;
- dyestuffs, as one good (kg);
- alum (kg), a mordant and a material of paper-making, mined at a few sites and sold under a state monopoly;
- clothing (piece);
- footwear (pair);
- hides and leather, as two goods (hide).

Paper and print:

- paper (kg), made from mulberry bark, bamboo and hemp. Besides writing, it was the material of printed money, of the vouchers and certificates described under Taxation and transfers, and of the paper offerings burned at graves;
- books (piece), printed from carved wooden blocks by the state's Directorate of Education, by prefectural offices, by monasteries and by commercial printers. The yearly calendar was printed for sale under a state monopoly.

Ink, brushes and inkstones are not tracked.

Metals:

- iron (kg), smelted in Hebei, Jingdong and elsewhere, increasingly with coal;
- copper (kg), mined under state control and bought by the state for its mints;
- lead and tin, as one good (kg), the other metals of the coinage;
- ironware and tools (kg), including ploughshares, pots and nails;
- bronze ware (kg), mirrors, vessels and bells, whose making the state restricted because it competed with the mints for copper;
- arms and armour (kg), made in the state's arsenals. Private households were forbidden armour, crossbows and other military weapons, and the gunpowder weapons of the period are counted here;
- precious metal (kg), silver and gold. Silver was a tax and tribute good and a means of large payments, but not a money of account (see Money);
- plate, jewellery and precious objects, as one good (kg), including the pearls, ivory and rhinoceros horn of the sea trade.

Wares and vessels:

- ceramics (kg), stoneware and porcelain from the great kiln districts, which also supplied the jars in which alcohol, oil and sauce were stored and carried;
- rope (kg);
- tung oil (litre), with the lime and hemp used to caulk boats;
- boats, held as carrying capacity (tonne of burden).

Fodder and manure:

- hay and straw, as one good (kg), a tax good, counted in bundles, for the army's and the post's horses;
- night soil and manure, as one good (kg). In the rice country town waste was collected and sold to farmers. The evidence is Southern Song, from Hangzhou and from Chen Fu's farming manual of 1149, and is borrowed here; around Kaifeng the trade is not attested in the same detail. It is tracked because it joins a town's sanitation to its hinterland's yields.

Livestock:

- horses (head), scarce and strategic: the Song held little good pasture, and the state bought war horses on the north-western frontier, largely with tea (see Military service);
- oxen and water buffalo, as one good (head), the plough animals. Their slaughter was forbidden by law, so they are draught stock and not meat;
- donkeys, mules and camels, as one good (head), the pack and cart animals of the north;
- sheep and goats, as one good (head);
- pigs (head);
- poultry, as one good (head).

Costly goods:

- aromatics and spices, as one good (kg): frankincense, sandalwood, pepper and the like, landed by foreign ships at the southern ports. The state took a share in kind and bought more by compulsion, and it paid merchants and soldiers partly in them (see The monopolies);
- medicines (kg), compounded and sold by state pharmacies in the capital (Song shi 165) as well as by private shops.

That is 68 goods, inside the design's ceiling of 100. Two things the period handled like goods are not on the list because they are claims and not things: the paper instruments of the state (salt and tea vouchers, monks' ordination certificates), which are described under Taxation and transfers, and money itself.

## Food supply

### Land and cropping

Two farming systems fed the Song, and the capital sat in one and ate from the other.

* The north was dry-farmed. Around Kaifeng the land carried winter wheat, then a summer crop of soybeans or late millet on part of it, or millet alone, so that a field gave two crops in some years and one in others, with little bare fallow. Yields depended on rain that came late and failed often. Mulberry trees for silkworms stood on the field edges and by the houses.
* The south grew wet rice in levelled, banked and irrigated fields. A paddy field needs water control that no single household can build: dykes against the rivers and the sea, sluices, ponds and channels. Much of the best land of the lower Yangzi was polder, reclaimed from lake and marsh behind a common dyke. Rice was started in seedbeds and transplanted, which saves seed and land and costs labour.

The ruleset gives each rural unit its land as dry field, paddy, mulberry and other trees, and waste, and for paddy the state of the works that water it. A unit whose dykes or channels are not kept up loses paddy.

Double cropping was spreading and was not yet general. In 1012 the emperor Zhenzong had 30,000 hu of Champa rice, an early-ripening and drought-resistant variety, brought from Fujian and distributed in the Yangzi, Huai and Liangzhe regions, to be planted on high fields (Changbian 77; Ho 1956). An early rice left time for a winter crop of wheat on the drained field, and wheat after rice was grown in parts of the lower Yangzi in the eleventh century. How far it had spread is disputed: Li Bozhong (2001) argues that the early varieties and the rice-wheat rotation were slow to spread and that Song yields have been overstated, and Liang Gengyao (2001) replies that the rotation existed and that its extent is what is in doubt (both as reported to this sketch from the articles, not read in full). Two rice crops a year in the far south were not verified for this sketch. The ruleset makes the share of paddy that carries a second crop a parameter of the rural unit, starting at 10 to 20% in the lower Yangzi and none elsewhere (estimate).

### Seed and yields

Yields are stated in the sources as shi a mu, by officials arguing a case, and are rules of thumb.

* The north. Officials planning the settlement of the north-western frontier in the 1070s reckoned "in a middling year, one shi a mu", and one of them "one shi a mu in a year, less a third for flood and drought" (Song shi 176). One shi a mu is about 880 kg of wheat or 720 kg of millet in the husk a hectare. The sketch starts wheat at 850 kg a hectare and millet at 750 kg, within a range of 400 to 1,500 (estimate from those rules of thumb).
* The south. Fan Zhongyan wrote in 1043 that the taxed land of Suzhou prefecture, 34,000 qing, yielded "two to three shi of rice a mu in a middling harvest" and over seven million shi in all (Da shouzhao tiaochen shishi). Two to three shi of husked rice a mu is 2,000 to 3,000 kg a hectare, on the best land in the empire, from a man arguing that the south could bear more. Liang Gengyao (2001, abstract) holds that one to two shi was common in the same plain and three exceptional. The sketch starts good paddy in the lower Yangzi at 1.5 shi of rice a mu, about 1,500 kg a hectare, within a range of 1,000 to 3,000, and ordinary southern paddy at 1,000 kg (estimate).
* Husking. Paddy gives about half its volume, and about two-thirds of its weight, in husked rice (estimate).
* Seed. No Song seed rates were verified for this sketch. Unmechanised Chinese farming recorded in the 1930s sowed roughly 75 to 110 kg of wheat a hectare, 10 to 20 kg of millet, and 50 to 100 kg of paddy for transplanted rice (Buck 1937, from memory of its tables, borrowed across eight centuries). The sketch starts at 100 kg for wheat, 15 kg for millet and 75 kg of paddy for rice. On those figures wheat returns about 8 to 1 and rice and millet 30 to 1 or more.

The last point matters to the mechanisms. In the other sketches seed is a quarter to a third of the crop and a failed harvest eats next year's seed. Here seed is a few per cent, and what a bad year destroys is the household's food and its ability to pay tax and debt.

### Year-to-year variation

* The north. The planning rule above expects to lose a third of a full crop, one year with another, to flood and drought. The sketch starts the northern dry-farmed yield at a coefficient of variation of 0.3 (estimate from that rule; the High Medieval France sketch uses 0.2 to 0.25 for rain-fed northern Europe).
* The south. Irrigated rice is steadier against drought and more exposed to flood. The sketch starts at 0.2 (estimate).
* Correlation. Drought struck the northern plain as a whole: in 1074 it brought refugees to the gates of the capital and the emperor to public penance (Song shi 15). But the capital's grain came from six circuits spread over a thousand kilometres of the south. The sketch starts the correlation between rural units at 0.7 within 100 km, 0.3 between the northern plain and the lower Yangzi, and lower still between the lower and middle Yangzi (estimates). The tribute system was built on that distance.
* Floods of the Yellow River are separate events, not harvest variation. A breach of the dykes drowned whole prefectures for years (see Water and public works).
* The famine of 1075–76 in Liangzhe is the test case for the south: a drought followed by epidemic, 1.3 million shi of tax rice remitted in the one circuit in 1075, and by Su Shi's count over 500,000 dead (memorial of 1090).

### Storage and loss

* Rice keeps better in the husk, so farms and relief granaries hold paddy and husk it as it is needed. The capital's granaries held husked rice, because that is what was shipped, and issued the oldest first.
* The state stored on a scale none of the other sketches approaches. About 1021 the capital's granaries held over 15.6 million shi (Wenxian tongkao 25), two and a half years of the canal's quota, and in 1067 the stock of rice was put at five years' issue (Wenxian tongkao 25; Song shi 175).
* Loss in store is not given by the sources read for this sketch. The sketch starts at 3% a year in a state granary and 8% on a farm (estimate).
* Loss in carriage was larger and is attested. In the 1060s the tribute fleet lost at least 200,000 hu a year (Song shi 175), about 3% of what it carried, and in 1091 Su Shi reported 4.5 million shi shipped the year before and over 300,000 short on arrival, about 7% (Wenxian tongkao 25). Most of it was theft by crews paid too little to live on.

### Carriage

The best statement of what land carriage could do is Shen Kuo's arithmetic of army supply (Mengxi bitan 11):

- a porter carries 6 dou of rice, about 35 kg, and a man eats 2 sheng a day, so a porter carries thirty man-days of food and eats one of them each day himself;
- one porter supplying one soldier can keep an army in the field for 18 days, and three porters for each soldier for 31 days, which allowing for the march home is an advance of 16 days;
- an army of 100,000 fighting men needs 300,000 carriers;
- a camel carries 3 shi, about 175 kg; a horse or mule 1½ shi, about 90 kg; a donkey 1 shi, about 59 kg.

Loads, speeds and relative costs by mode are not given in Song sources read for this sketch, and are borrowed from the Tang administrative code of the eighth century (Tang liudian 3), which fixed them for state freight:

- a day's journey: 70 li for a horse, 50 li on foot or with a donkey, and 30 li for a cart, which at the Tang li of about 0.55 km is about 38, 27 and 16 km;
- a laden boat going upstream: 30 li a day on the Yellow River, 40 on the Yangzi and 45 on other waters, about 16 to 25 km; going downstream 150, 100 and 70 li, about 38 to 82 km;
- freight for 100 jin over 100 li: 100 coins by pack animal, 90 by cart, 15 or 16 by boat upstream and 5 or 6 downstream.

The ratios are what the ruleset takes from the Tang code: a cart costs about six times a boat going upstream and fifteen to eighteen times a boat going down. The levels are estimates built from this sketch's wages. A cart with the Tang load of 1,000 jin, about 630 kg, covers about 11 tonne-kilometres a day, and a carter at 100 coins with two animals at 40 coins each costs 180 coins a day, so carriage costs about 17 coins a tonne-kilometre loaded and twice that if the cart returns empty. The sketch starts road carriage by cart at 25 coins a tonne-kilometre, pack animals at 28, a boat upstream or on a canal at 4 and a boat downstream at 1.5. A porter, at 35 kg and 27 km for a day's wage, costs about 100.

At those rates carting a tonne of rice 100 km costs 2,500 coins, 18% of its value at the capital's price (see Prices), and bringing it 600 km up the Bian Canal costs about the same. That is the geometry of the capital's supply: a ring of carts about 100 km deep, and a canal that reached as far again as the Yangzi.

The canals:

* Boats on the canal between the Huai and the Yangzi carried no more than 300 shi, about 18 tonnes, until locks replaced the haul-over weirs, after which they carried 400 shi and official boats up to 700 (Mengxi bitan 12). The Bian Canal was kept to a depth of 6 chi, about 1.9 m, "enough for laden boats to pass" (Song shi 93).
* Boats going up the Bian were hauled against the current by gangs of trackers on the towpath. The Qingming scroll shows one such gang and the lowering of a mast at a bridge.
* The canal's season and the number of trips are under Calendar.

### The tribute grain

A large city may be fed by the state from beyond its hinterland, and Kaifeng is the worked example, as Rome is in the Imperial Rome sketch. The mechanism is the same one: grain taken as tax in distant provinces arrives as the state's own stock, with only its carriage to pay. What differs is how it reached the people who ate it.

* The quota. From 1007 the Bian Canal's quota was 6 million shi of rice a year (Song shi 175), about 354,000 tonnes. Shen Kuo gives its division among the six south-eastern circuits: Huainan 1,300,000 shi, Jiangnan East 991,100, Jiangnan West 1,208,900, Jinghu South 650,000, Jinghu North 350,000 and Liangzhe 1,500,000, with surpluses bringing the receipts to 6.2 million (Mengxi bitan 12). In 1072 the Guangji Canal from the north-east had a quota of 620,000 shi and the Huimin Canal from the south-west 600,000 (Song shi 93), mostly millet and pulses.
* Deliveries. The Bian carried 5.8 million shi about 995, 7 million about 1008 and 5.755 million in 1065 (Song shi 175), and 4.5 million in 1090 (Su Shi, in Wenxian tongkao 25). No totals were found for the 1070s or for Huizong's reign.
* The relay. Until 1104 grain moved in stages. Boats of each southern circuit brought it to transfer granaries at Zhenzhou, Yangzhou, Chuzhou and Sizhou, on the Yangzi, the connecting canal and the Huai, and went home with salt. The Bian's own boats carried it from there to the capital, four round trips a year (Song shi 175). The granaries' stock let the system send the quota in a year when one circuit's harvest failed, and buy grain where it was cheap to make it up.
* Direct shipment. In 1104 the relay was replaced by through convoys from each circuit, under a rule that "in plenty nothing extra is bought, and in dearth nothing is shipped in substitute". The buying fund was spent, the transfer stocks ran down, a short harvest could no longer be covered, and by 1112 the capital was short of grain (Song shi 175). The court ordered the relay restored in 1109, 1123 and 1126. The episode is the period's own experiment in removing a buffer stock.
* The fleet. The state built its boats, 3,237 in a year at the end of the tenth century and fewer later, and crewed them with soldiers of the prefectural army, some of whom never went home again (Song shi 175). By Shenzong's time most hands were hired men, and from 1069 private boats were hired to carry part of the quota.
* Who ate it. The capital's granaries, 25 by the official list and over 50 by Meng Yuanlao's count (Song shi 165; Dongjing meng Hua lu 1), issued it as the rations of soldiers and the salaries of officials. A ration was more than its holder ate (see Consumption per head), and the surplus was sold. Zhang Fangping wrote in 1072 that "those who look to the state granaries for their food are not only the armies: of the gentry and commoners of the capital, more than half wait to be filled from what is left over of the army's rations" (Song shi 93).

So the state's grain reached the market through the households it paid. The quota alone, 354,000 tonnes, is more than the 200,000 tonnes that a million people eat at this sketch's 200 kg a head, and the rest went to stock, to brewing, to fodder and to the country round about. Private merchants brought rice and wheat as well, on the same canals, and the sketch cannot say what share of the capital's food they supplied; no figure was found. The starting value is that state grain is two-thirds of the capital's staple supply (estimate).

The reference town receives no tribute grain. It is fed from its own county, and it sees the fleet pass.

### Markets

* Grain, food and everything else were sold in shops and from stalls along the streets, at any hour the seller chose (see Settlements and their growth). There was no market place through which grain had to pass and no offence of buying to sell again. The other sketches' rule that grain sold in a town passes through a market is off.
* Wholesale trade passed through brokers (yaren), who brought buyer and seller together, vouched for the bargain and took a commission, and whom the state licensed and held answerable for the tax due on the sale.
* The price of wheaten food and cooked food was not regulated. There is no assize.
* A large city has specialised wholesale markets where a good arrives. In Kaifeng fresh fish came in each morning by three western gates, "several thousand loads" of it (Dongjing meng Hua lu 4); pigs came in at dusk by the Nanxun gate; and grain was landed at the granaries and wharves along the Bian inside the east water gate.
* Markets ran at night. "The night market goes on until the third watch is done, and by the fifth watch it is open again", and it was held "even in the great winds, snow and rain of the winter months" (Dongjing meng Hua lu 3). In the simulation a market's hours are a parameter that is not tied to daylight.
* Rural markets are in the Calendar and under Settlements and their growth.

### Stockholders

* The state is the largest by far: the capital's granaries, the transfer granaries of the canal, the prefectural granaries that fed the garrisons, and the relief granaries below.
* Landlords hold the rent grain of their tenants, and the richer farming households hold their own crop. Both lent grain to poorer neighbours in the spring at high interest, to be repaid at harvest (see Credit).
* Rice merchants and boat-owners hold stock in the towns and in transit.
* Monasteries hold the produce of their estates.
* Soldiers and officials hold a month's ration at a time, and sell what they do not eat.
* Poor households in town hold almost nothing and buy by the day.

The design's stock release rule applies to the private holders. The state's stocks follow the rules given under Granaries and relief.

### Consumption per head

The ruleset gives consumption by age and sex as fractions of an adult male equivalent. Grain supplied a larger share of the diet than in the other sketches, perhaps 85% of calories (estimate), since there was no dairy, little meat for most people and no ale.

- Staple grain. The sources give three rations. Shen Kuo's working ration for a man on the march is 2 sheng of rice a day, about 1.2 kg (Mengxi bitan 11). The relief ration is 1 sheng a day for an adult, about 0.6 kg, and half for a child: Zhao Bian's at Yuezhou in 1075, the Guanghui granaries' and the poorhouses' are all the same (Zeng Gong, Yuezhou Zhao gong jiuzai ji; Song shi 176, 178). A soldier of the prefectural army drew 2 shi a month (Song shi 194), over 6 sheng a day, which fed his household. The sketch starts an adult male equivalent at 1.3 sheng of rice a day, about 0.77 kg and 280 kg a year, within a range of 1 to 2 sheng (estimate between the relief and the marching ration). Averaged over all ages that is about 200 kg a head. In the north the same weight is eaten as millet and wheat.
- Salt: 4 to 6 kg a head a year (estimate; the monopoly's sales and prices are under The monopolies).
- Alcohol: 20 to 60 litres a year for an adult man in a town (estimate, to be set from the monopoly's revenue).
- Tea: 0.5 to 1 kg a head a year in a town (estimate).
- Meat and fish: 5 to 15 kg a head a year in a large city and less elsewhere (estimate).
- Fuel: 1 to 2 tonnes of firewood for a household a year, or about half that weight of coal (estimate).
- Cloth: one bolt of silk or two of hemp for each adult every year or two (estimate; a soldier was issued clothing in spring and in winter).
- Water: 10 to 20 litres a head a day (estimate, as in the other sketches).

A household of five, about 3.5 adult male equivalents, needs about 980 kg of rice a year, 16.6 shi. For this check, assume a labourer in the capital who earns 100 coins a day for 280 days, 28,000 coins a year. That is an assumption about one household, not what the simulation pays.

- Bought as rice at 800 coins a shi, the household's grain costs about 13,300 coins, 47% of the wage.
- A room at 15 coins a day costs about 5,400 coins, 19% of the wage (see Dwellings and rents).
- Salt for five at 5 kg a head and 65 coins a kilogram costs about 1,600 coins, 6% of the wage, most of which is the state's margin.

Rice, rent and salt take about 72% of the wage. This household stands between those of the High Medieval France sketch, where bread alone takes 62 to 96%, and the Late Medieval England sketch, where bread and ale take about half. A doubling of the price of rice puts it into hunger, and the state's relief was aimed at exactly that case.

### Prices

No price series was verified for this sketch. The starting values are estimates from the prices that officials quote in memorials of the 1040s to 1080s, as collected in the price histories of Peng (1994) and Cheng (2008), both taken at second hand:

- rice at Kaifeng about 800 coins a shi, 13.5 coins a kilogram, within a range of 600 to 1,000; in the lower Yangzi about 600 coins a shi, 10 coins a kilogram; in a famine two to three times as much;
- wheat in the north about 500 coins a shi, 10 coins a kilogram, and millet in the husk about 350 coins a shi, 8 coins a kilogram (estimates, set a little below rice by weight);
- plain silk at 1,000 to 1,500 coins a bolt, the rates at which the state commuted it (Song shi 175);
- salt at the state's price, 34 to 47 coins a jin by grade and place, 54 to 74 coins a kilogram (Song shi 181), five times the price of rice by weight;
- ferment for brewing at the state's price in Kaifeng, 155 coins a jin (Song shi 185).

Prices in the capital rose in Huizong's reign, with the large coins and the paper; salt was 60 to 70 coins a jin in the Xuanhe years (Song shi 182). The ruleset's prices are those of about 1080.

### Granaries and relief

The Song state kept grain against dearth as a matter of routine, in three kinds of granary, and acted in a famine by a known procedure. In the other medieval sketches public stocks are the exception and alms the rule; here it is the reverse, and the relief is the state's.

* The Ever-Normal Granaries (changping cang). Every prefecture had one from 1006. The rule was to buy at harvest a little above the market price and to sell in the lean months below it, "the reduction never to go below the cost" (Song shi 176). A prefecture of 10,000 households bought about 10,000 shi a year, and none more than 50,000. In 1069 their capital in grain and money across the empire was 14 million strings and shi, or over 15 million with the Guanghui stocks (Song shi 176). From that year most of it was lent out as Green Sprouts loans (see Taxation and transfers), which is what its critics held against the reform: a stock kept for dearth had become a loan book.
* The charitable granaries (yicang). A surcharge on the land tax, stored in the county and given out in famine. The rate was one dou for each shi of tax at its first founding in the 960s and one dou for each two shi, 5%, when it was re-founded in 1077; it was abolished in 1085 and restored in 1094 (Song shi 176).
* The Guanghui granaries, founded in 1057. They were endowed with land that had fallen to the state when households died out without heirs, and its rent fed the old, poor and sick of the towns at one sheng a day (Song shi 176).

The procedure in a bad year:

* Remission of tax. Farmers reported a loss by the fourth month for the summer crop and the seventh for the autumn crop. The magistrate and his deputy inspected the fields, the prefecture sent an official to inspect again, and the finance commission fixed the share of the tax remitted (Song shi 173). The remission is in proportion to the assessed loss.
* Sale at a reduced price from the Ever-Normal stock.
* Free grain to those listed as unable to feed themselves.
* Work relief: hiring the hungry on public works.
* Persuading the rich to sell or give grain, with ranks and honours as the reward.
* Sheltering refugees, and enlisting the able-bodied men among them as soldiers. An edict of 1068 ordered the prefectures to recruit the famine-stricken into the prefectural army (Song shi 193).

Zhao Bian's relief of Yuezhou in 1075–76, recorded by Zeng Gong, is the worked example with numbers. Before the famine arrived he had the counties count those who could not feed themselves, 21,900 and more. He raised over 48,000 shi from rich households and monasteries, and gave each listed adult one sheng a day and each child half. He sold over 52,000 shi of state grain at a steady price to those who could pay. And he hired the people to repair 4,100 zhang of the city wall, about 12.8 km, using 38,000 days of labour (Yuezhou Zhao gong jiuzai ji). At 0.8 sheng a head, 21,900 people eat about 175 shi a day, so the 48,000 shi fed the list for nine months (derived).

Fu Bi's relief of Qingzhou in 1048 is the example for refugees. He scattered several hundred thousand people fleeing a Yellow River flood through more than 100,000 public and private buildings, and did not gather them at gruel kitchens, where they would sicken; he fed them from grain raised from the rich and from state stocks; and he enlisted over ten thousand of the men as soldiers (Song shi 178, 313).

The capital had four older houses for the old, sick and destitute, the Futian yuan, which from the 1060s fed about 300 people each, and which in a hard winter took in more from the streets until the spring (Song shi 178, from memory of the passage, not checked for this sketch).

In Huizong's reign the court made standing institutions of what had been emergency measures, first in the capital and then in the prefectures (Song shi 19, 178; Scogin 1978):

- the poorhouse (juyang yuan), ordered for the capital in 1102 and funded from the property of households that had died out. Its ration, in a rule of 1120, was one sheng of rice or millet and ten coins of official count a day, and half for a child;
- the infirmary (anji fang), from 1102, for the sick poor. Its model was the hospital Su Shi founded at Hangzhou in 1089 with 2,000 strings of surplus funds and fifty liang of his own gold (Song shi 338);
- the paupers' cemetery (louze yuan), from 1104;
- the state pharmacies, which compounded medicines and sold them cheaply.

In the ruleset the Ever-Normal Granary is the public stockholding of the Imperial Rome and Late Medieval England sketches with both a buying and a selling rule. The relief list is an entitlement with a list of holders, as Rome's dole is, but one that opens when a famine is declared, admits by need and closes at the next harvest. The poorhouse and infirmary are institutional households kept from an endowment.

## Labour

### Statuses of person

A status is legal standing, separate from class. The Song had fewer statuses than the other three sketches and no hereditary orders. Nearly everyone was a free commoner under one law. What set people apart in law was a relation to the state, entered in a person's own lifetime: holding office, being enlisted, being ordained.

* Commoner (liangmin). Free, able to own, sell and bequeath property, to move, and to sit the examinations. Merchants and artisans were commoners like farmers; the old bars on their sons entering office had lapsed in practice (at second hand).
* Official (guan). A holder of one of the nine ranks, civil or military. An official's household was registered as an official household (guanhu). It was free of drafted service, and when service was commuted for money it paid half (Song shi 177); it was not free of the land tax. An official was punished more lightly than a commoner for the same offence, wore the colours of his rank, and above a certain rank could place sons and kinsmen in office without examination (the yin privilege). The status was earned, mostly by examination, and ended with the holder: a family that produced no new official fell back among the commoners within a generation or two.
* Clerk (li). The men who kept the registers and wrote the documents in every office, locally recruited, without rank, and until the 1070s mostly without salary, living on fees. The New Policies put many of them on salaries and punished fee-taking (at second hand, from Smith 2009).
* Soldier. A man enlisted in the imperial or the prefectural army was tattooed with the mark of his unit, served for life, came under military law, and lived with his family in his unit's camp, the family drawing rations (Song shi 193). It is a status that cannot be left.
* Monk, nun or Daoist priest. Ordination needed a certificate from the state, which from the late 1060s it sold (see Sale of status). The ordained paid no poll tax and owed no service, and their monasteries paid service money at half rate.
* Imperial clansman. The emperor's agnatic kin, several thousand by the end of the period, were kept on stipends in the capitals and barred from ordinary office until the 1070s (from memory, not checked for this sketch).
* Servant under contract. Slavery survived in the law code the Song inherited from the Tang, but by this period most household servants were free people hired for a term of years under a written contract made through a broker: men servants (renli) and maids (nüshi). "Whoever hires men servants, stewards, cooks or craftsmen finds a head of the trade to supply them; whoever seeks a maid is taken to a broker" (Dongjing meng Hua lu 3). For the term of the contract a servant stood below the master in law, and an offence against the master was punished more heavily. The law is reported to have limited such contracts to ten years (not verified for this sketch). Concubines were taken the same way, by contract and payment to the woman's family. The ruleset expresses all of them as one status with a term, entered by contract for an advance, in which the wage is keep.
* Foreign merchant. In the seaports merchants from overseas lived in their own quarter under a headman of their own, who answered to the prefect; Zhu Yu describes the one at Guangzhou (Pingzhou ketan 2, from memory of the passage). It fills the place of the alien in the Late Medieval England sketch.

Tenants were free. A tenant in most of the empire could leave after the harvest without the landlord's leave, by an edict of 1027 (Song huiyao, shihuo 1, at second hand). In the gorges of eastern Sichuan and a few other regions tenants were bound to their landlords, who could by a rule of 1205 "command the service of the tenant himself, but not of his family" (Song shi 173). Whether a tenant may leave is a parameter of the region.

The state also sorted households, as distinct from persons, for its own purposes: host or guest, rural or urban, and by grade of wealth. Those categories decided what a household paid and owed, and are described under Household registration and grades.

### Households

* The mean household is about 5 (see Demography and health).
* Rich households were larger by their servants, maids and concubines, and an official's by his clerks and followers as well. The sketch starts with resident servants in 5 to 10% of households in the reference town and 15 to 20% in the capital (estimate).
* Officials' households moved. An official served a term of about three years in a post away from his home prefecture and was then reassigned, so the households of the magistrate and his colleagues are residents for a term, housed in the government compound or in rented houses.
* Soldiers' households lived in the camps (see Institutional households).

### Occupations

No source lists Kaifeng's working people as the Paris tax rolls list those of Paris. Dongjing meng Hua lu names its trades street by street, without numbers, and the Qingming scroll shows several dozen of them at work. A count of 414 trades survives for the Southern Song capital, Hangzhou, a century later (from memory, not checked for this sketch), and is borrowed for the range.

The groups that matter:

- food and drink: rice shops; flour mills; makers of buns, cakes and noodles, of whom the largest in Kaifeng kept "more than fifty ovens" each (Dongjing meng Hua lu 4); cookshops and restaurants; wine halls, of which the capital had 72 licensed to brew and "beyond counting" smaller houses that bought from them (Dongjing meng Hua lu 2); tea houses; butchers, fishmongers and fruiterers; and street vendors of every kind of cooked food;
- cloth and clothing: silk and cloth shops, weavers, dyers, tailors, makers of hats, shoes and combs;
- building: carpenters, masons, tilers, plasterers and painters, hired by the day;
- transport: boatmen and trackers on the canals, carters, muleteers, porters, and sedan-chair bearers;
- trade and credit: brokers; keepers of the warehouse-inns where merchants lodged and stored goods; pawnbrokers; dealers in gold, silver and silk; and dealers in the state's vouchers (see The monopolies);
- services: bathhouse keepers, barbers, physicians and druggists, diviners, scribes, entertainers, water-carriers, well-cleaners and night-soil carriers. Water-carriers "each have their own streets and lanes as their territory" (Dongjing meng Hua lu 3);
- the state: officials, clerks, runners, soldiers, the artisans of the state workshops, arsenals and mints, granary and wharf hands, and the staff of the tax stations and monopoly offices;
- religion: Buddhist monks and nuns and Daoist priests;
- farming: market gardeners at the edge of every town.

In the reference town perhaps a tenth of household heads work land around it, and a tenth are in the state's pay (estimate).

### Working hours

* Work followed daylight. The state's own building manual scales a day's task by the season: "long work-days are those of the fourth, fifth, sixth and seventh months; medium, of the second, third, eighth and ninth; short, of the tenth, eleventh, twelfth and first", with the medium day as the standard and the long and short days a tenth more and a tenth less (Yingzao fashi 2). The ruleset derives working hours from daylight at the town's latitude, as the other sketches do; at Kaifeng that gives a longer winter day and a shorter summer one than at Paris or London.
* Trade did not stop at dusk in a large city (see Markets).
* There was no weekly day of rest (see Calendar).

The days a person works are a result of the simulation. As a calibration check, a fully employed labourer in a town might be paid for 280 to 320 days a year (estimate).

### Wages

No wage series was verified for this sketch, and the evidence for private wages is scattered remarks. Pay from the state is in the statutes.

- Unskilled labourer in a town: about 100 coins a day, within a range of 50 to 150 (the figure commonly drawn from Cheng's collection of cases, at second hand). In the ruleset's base unit that is 10,000 units.
- Craftsman: 150 to 300 coins a day (estimate, at one and a half to three times the unskilled rate).
- Soldier of the imperial army: 300 to 1,000 coins a month, in five grades, and 700 to 5,000 for the palace guards; of the prefectural army, 300 to 500 in three grades. With it came grain, 2 shi a month for prefectural units, an allowance of 100 coins for sauce and vegetables, and clothing of silk and floss in spring and winter (Song shi 194). The lower grades were often paid short. A soldier on 500 coins and 2 shi of rice a month received about 2,100 coins in value, a little less than a labourer in full work, with his housing provided and his rice not exposed to the market.
- County magistrate: 10 to 20 strings a month according to the number of households in his county, in the schedule of about 1080 (Song shi 171), with grain, cloth and the rent of the land attached to his office besides.
- The lowest civil rank: 7 strings a month, by a rule of 1108. A chief councillor: 300 strings (Song shi 171).
- Servant under contract: keep, clothing, and an advance to the family (estimate).
- Hired farm hand: keep and a small sum by the season (estimate).

A magistrate's salary in coin was thus three to seven times a labourer's earnings, and a chief councillor's about a hundred times.

### Terms of hire

- By the day, in money, without keep: labourers, porters and building craftsmen, hired through the heads of their trades or at the bridges and gates where they waited.
- By contract for a term of years, with keep: servants, maids and apprentices.
- By the month for life, in money, grain and cloth: soldiers.
- By the month for a term of office, in money, grain, cloth and the rent of office land: officials.
- By the state at a set rate (hegu, "harmonious hire"): craftsmen and carriers engaged for public works. The building manual counts a hired man's daily task as a third less than a soldier-craftsman's (Yingzao fashi 2).
- By draft, without pay: the service posts before 1071, and labour on the dykes (see Service: drafted and hired).
- By the share of the crop: tenants (see Tenure).
- By the piece, on an advance of money or materials: silk-weaving households working for the state or for merchants (see Surcharges, conversions and purchases).

### Trade associations

The traders and craftsmen of each kind in a town formed a hang (行), a word that first meant the row of shops of one trade in a Tang market. By this period a hang was the body of a trade's households under a head (hangtou or hanglao), wherever in the town they kept shop (Shiba 1970). It is the nearest thing in the ruleset to the craft guild of the medieval sketches, and it differs from one at almost every point.

* It existed for the state's convenience as much as for its members'. The hang's chief duty was to supply what government offices and the palace wished to buy, at prices the offices set, with the head answerable for delivery. In 1073 the trades of the capital complained that the duty was ruinous, and the office set up to hear them proposed that each trade "pay guild exemption money in proportion to its profits, to be used for the salaries of clerks, and be freed of the duty of supply" (Song shi 186). So the duty was commuted to a monthly tax, the mianhang qian. In 1080 those paying less than 100 coins a month were excused, which removed 8,654 payers from the rolls (Song shi 186). Figures of about 6,400 trade households paying about 43,000 strings a year are quoted in the secondary literature for the capital and were not checked for this sketch.
* It did not control entry. No source read for this sketch shows a hang fixing terms of apprenticeship, limiting the number of masters or holding a legal monopoly of its trade.
* It conferred no status. There is nothing like the freedom of an English town.
* It supplied labour. The head of a trade found workers for those who wished to hire them.
* It marked its members. "The gentry, farmers, craftsmen and merchants, and the households of every trade, each dress in the manner proper to them and do not dare to go beyond it" (Dongjing meng Hua lu 5).

The ruleset expresses a hang as a corporate actor tied to an occupation, whose members owe a levy to the state, either in goods delivered at a set price or in money, and whose head assigns it.

### Institutional households

* Army camps. A unit lived with its families in a walled camp, kept by the state. The quota of imperial troops for the capital region was set at 62,000 in 1070 (Song shi 187); with their families they were a fifth or more of the capital's people (estimate). The reference town has the sheriff's archers and a detachment of the prefectural army, 50 to 150 men (estimate).
* The palace. The emperor's household of palace women, eunuchs, guards and servants numbered several thousand (estimate), and the imperial clan was housed in its own residences.
* Government compounds. A county's yamen held the magistrate's court and residence, the clerks' offices, the jail, the treasury and the granary inside one wall.
* Schools. The Imperial University had 2,400 students in 1079, 2,000 in the outer hall, 300 in the inner and 100 in the upper, who boarded there (Song shi 157). Prefectures and, from the 1100s, counties kept schools with endowed land.
* Monasteries. Buddhist and Daoist houses, from a village cloister of a few monks to the great houses of the capital. They held land, and ran mills, pawnshops, bathhouses and inns. Xiangguo si let its courts for a market five times a month (Dongjing meng Hua lu 3).
* State workshops, arsenals and mints, worked by enlisted craftsmen and convicts as well as hired men.
* Post stations and relay posts on the main roads, manned by soldiers.
* The poorhouses and infirmaries of Huizong's reign (see Granaries and relief).
* Examination candidates. Every third year several thousand candidates, with their servants, came to the capital for the examination in the spring, and lodged in inns and monasteries for months. It works as the itinerant household of the other sketches does: a gathering that arrives for a season.

## Classes

A class is a household's social standing. It governs the household's dwelling, consumption, make-up and ladder of wants, and it is separate from status. The period's own scheme, the four peoples of gentry, farmers, craftsmen and merchants, is a ranking of callings and not a set of legal orders. The classes below are the ruleset's. Incomes are for a household fully employed or with its full holding, as a check, and all shares of households are estimates.

The classes, in order of precedence from lowest to highest:

1. The destitute. Defined by the lack of an occupation or holding: beggars, the old and sick without kin, and refugees. Income: relief, at one sheng of grain and ten coins a day where a poorhouse exists, and alms. Dwelling: a place in a poorhouse or monastery, a shed against a wall, or none. Where: by the gates, bridges and temples. Share of households: 3 to 5% in the reference town and 5 to 10% in the capital, and far more in a year of refugees.
2. Labourers and soldiers' households. Day labourers, porters, boatmen, trackers, carters without a team, pedlars and servants living out, and the households of common soldiers. Income: about 28,000 coins a year in full work; a soldier's pay and rations come to about the same. Wealth: clothing and a few tools. Dwelling: a rented bay, or a hut in a camp. Where: back lanes, the suburbs outside the gates, the canal banks and the camps. Share: about 35% in the reference town and 45% in the capital.
3. Tenants. Rural households without land of their own, registered as guest households, farming 30 to 60 mu of another's land for a share. Income: their food and little else. Dwelling: a farmhouse on the landlord's land or in a village. Share: about 5% in the reference town, on its edges; about a third of households in the country.
4. Smallholders. The lower grades of landowning households, with 20 to 50 mu, 1 to 3 ha, who feed themselves, pay the land tax, and in most years borrow in the spring. Dwelling: a farmhouse with a yard. Share: about 5% in the reference town; about half of households in the country.
5. Artisans, shopkeepers and clerks. The crafts, the keepers of shops, cookshops and small wine houses, brokers, carters with a team, boat-owners, and the clerks and runners of government offices. Grades: apprentice, hired hand and proprietor. Income: 40,000 to 100,000 coins a year. Wealth: tools and stock, and for some a house. Dependants: an apprentice or a servant. Dwelling: a shop of one to three bays with rooms behind or above. Where: the street frontages. Share: about 40% in the reference town and 35% in the capital.
6. The rich without rank. Landlords of several hundred mu and more, wholesale merchants, pawnbrokers, holders of the state's wine franchises, and the owners of urban rental property. These are the upper grades of the state's registers, rural and urban. Income: from a few hundred strings a year to tens of thousands. A minister of the 1010s said that in the capital "those with property of a million strings are very many, and those with a hundred thousand are everywhere" (Wang Dan, in Changbian 85, from memory of the passage). Dependants: 3 to 20 servants, maids and concubines. Dwelling: a house of several courtyards. Where: the main streets and the quieter wards behind them. Share: about 8% in the reference town and 5% in the capital.
7. Officials and their kin. Households of serving and retired officials, of men with degrees awaiting posts, and of the imperial clan. Grades: the nine ranks, with the imperial clan above them. Income: from 7 strings a month with allowances at the bottom to 300 at the top, and for most a landed estate at home besides. Dependants: 5 to 50 servants, clerks and followers. Dwelling: the government compound that goes with a post, a rented house in the capital, or a mansion with a garden. Share: about 1% in the reference town and 3 to 5% in the capital.

The ruler is placed as in the other sketches: the state is a corporate actor, the emperor's family a household of the highest class at the imperial grade, and the palace an institutional household kept by the state.

Precedence and wealth diverge sharply. An official of the lowest rank on 7 strings a month outranks any merchant, pays half the service money, and is addressed and seated accordingly. The Imperial Rome sketch has the same divergence, between the orders and the rich freedman. The difference is in what closes the gap. In Rome the freedman's son could enter the council; here the merchant's son could sit the examinations, and a family converted wealth into rank by paying for a son's education. So schooling is on the ladder of wants, and the examination is the rule by which a household changes class.

Ladders of wants:

- The destitute, labourers and tenants: grain, salt, fuel and rent, then sauce, oil and tea, then alcohol and meat on feast days, then cloth and shoes, then a few pots and bedding.
- Smallholders: seed, the land tax and service money, and the repayment of the spring's loan, then grain, salt and fuel, then cloth, an ox or a share in one, and iron tools, then more land.
- Artisans, shopkeepers and clerks: grain, rent and fuel, then cooked food, tea and alcohol, then cloth, then the stock of the trade, then a servant, a son's schooling, and a house of their own.
- The rich without rank: all the above in larger amounts, then silk, meat daily, servants and concubines, books and a tutor for the sons, then land and rental houses, then a rank bought by contribution, gifts to monasteries, and a garden.
- Officials: all the above, then fine silks, a collection of books, paintings and antiques, a garden, land at home, and an endowed estate for the lineage (see Tenure).

Land is on every ladder from the smallholder up. It was the one safe store of wealth, and was freely for sale.

The state fixed part of the ladder by law. "A commoner's house may be five roof-purlins deep, with a gate of one bay and two side-slopes, and no more" (Song shi 154); brackets, painted beams and coffered ceilings were for officials, and the colours of an official's robe followed his rank. The ruleset expresses such rules as a cap on the building types and goods a status may have, as the Late Medieval England sketch does.

How class is fixed. A household's class is set by the occupation, tenure and status of its head, re-evaluated yearly. Movement was freer than in any of the other sketches:

- A tenant who saved bought land and was registered as a host household; a smallholder who could not pay his debts sold his and became a tenant.
- A rich household rose in the state's grades as its property was reassessed, which raised its dues and did nothing for its standing.
- A man who passed the examinations became an official whatever his birth. Four to eight hundred took the highest degree at each triennial examination in this period, out of some tens of thousands who sat the prefectural rounds (Chaffee 1985, at second hand).
- Rank could be bought, by contributing grain in a famine or money to the treasury, and inherited once through the yin privilege.
- An official's descendants without office fell back to the class their property gave them.

## Tenure

There were no lords, fiefs or manors. Land was private property under the state, and the forms of tenure are few. Each is given in its general form, with the capital region as the worked example.

### Kinds of tenure

* Private ownership. Land held by a household and registered in its name at the county for tax. It could be sold, pledged, let and divided without anyone's leave. A sale was made by a written deed, which the county stamped on payment of a tax on the price; the rate was not verified for this sketch. Kin and then neighbours had first refusal, by a rule in the law code: "first ask the near kin; if the kin do not want it, ask the four neighbours; if the neighbours do not want it, others may buy" (Song xingtong, at second hand). Officials held land without limit (Song shi 177), and the state made no attempt to equalise holdings.
* Conditional sale (dian 典). The owner hands over land or a house for a sum, and may redeem it for the same sum later; meanwhile the buyer has the use and the income, and the tax. It is how a household raised money on land without losing it for good, and how land passed from debtors to creditors when it was not redeemed. Parameters: the sum as a share of the full price, and the term within which redemption is allowed.
* Tenancy for a share. The landlord supplies the land and the tenant the labour, and they divide the crop. Su Xun, in the 1050s, has the landlord take half: "of what the field brings in, he has half and the cultivator has half" (Tian zhi, from memory of the passage). The landlord's share was larger where he supplied the ox, the seed or the house (estimate from Southern Song cases). It is the share tenancy of the other sketches, as the usual tenure of the landless and not an occasional one.
* Tenancy for a fixed rent in grain. Usual on state land, school land and the estates of absentee owners in the lower Yangzi.
* State land. In about 1080 the state held 63,393 qing of the 4,616,556 qing on the registers, 1.4% (Wenxian tongkao 4). It included land that had fallen to the state when a household died out, the land attached to local offices to supplement salaries, the endowments of schools, military farms on the frontiers, and pastures. All of it was let to tenants.
* Monastic land. Held by a monastery as a body, by gift and purchase, and worked by tenants. It paid the land tax.
* Lineage estates. From 1050, when Fan Zhongyan endowed one for his kin at Suzhou, an official might give land to his lineage as a body, inalienable, its rents paying grain and cloth to every member and the costs of weddings, funerals and schooling. It is the endowed trust of the Late Medieval England sketch.

Registered land came to 31 mu, 1.8 ha, for each registered household in 1080, and 46 mu, 2.7 ha, for each landowning household (derived from Wenxian tongkao 4 and 11). Much land was off the registers, which is what the survey of 1072 was meant to cure.

Inheritance divided property equally among sons, with a dowry for daughters. When a household died out without sons, the law gave part to daughters and the rest to the state. The ruleset's bequest rule, from the Late Medieval England sketch, has equal shares for sons and the state as heir of last resort.

Hills, marshes, lakes and rivers that were nobody's registered property were open to all for fuel, fishing and reeds. The other sketches' common right, held by a defined set of households over defined land, is not needed. What the period shows is the reverse of enclosure with the same effect: the rich reclaiming lakes and marshes for paddy, and the villages below losing their water.

### Who owned urban property

Houses and plots in towns were private property, bought and sold like land, and taxed by the state through a house tax and a plot tax (see The two-tax). There was no ground landlord over a town and no division of it into lordships.

In the capital the largest single landlord was the state. An office, the Dianzhai wu, let houses and shops belonging to the government, by the bay and at a rent reckoned by the day. In 1017 it held 23,300 bays with a rent roll of 140,093 strings a year, in 1025 26,100 bays and 134,629 strings, and in 1077 14,626 bays (Song huiyao, as quoted by Wu Gou; at second hand). The 1017 figures come to about 13 coins a bay a day. Officials, monasteries and rich commoners owned rental houses on a large scale too, and the remark that in the capital even high officials rented their houses is common in the period (not verified for this sketch). In the reference town most households own the house they live in, and in the capital most rent (estimate).

### Dwellings and rents

A dwelling is a kind of building and a share of it. Houses were counted in bays, and a household rented one bay, several, or a whole courtyard. The starting values are estimates, anchored on the state's rent roll above:

- a bed in an inn or lodging house in the capital: 5 to 10 coins a night;
- one bay in a back lane of the capital: 10 to 20 coins a day, 3,600 to 7,200 a year;
- a shop of two bays on a street in the capital with a room behind: 50 to 150 coins a day;
- a house of one courtyard, eight to twelve bays, in the capital: 5 to 15 strings a month;
- a mansion of several courtyards: 30 strings a month and upward;
- in the reference town, a third to a half of the capital's rent for the same space.

At those rents a labourer's bay in the capital costs 13 to 26% of a full year's wage, more than the rooms of the Late Medieval England sketch's London and about what the Imperial Rome sketch's upper floors cost.

### Credit

Debt runs through the period's countryside, and the New Policies were in part an attempt by the state to take over the lending.

* Grain and money were lent privately in the spring against the harvest. The reformers' case was that farmers borrowed from the rich "at interest that doubles the debt" within the season (at second hand, from the reform debates in Smith 2009).
* Pawnshops, kept by rich households and by monasteries, lent on pledges of goods.
* The state lent to farmers under the Green Sprouts law, and to traders through the State Trade Bureau on the security of land, houses, gold or silver, or the guarantee of three others, at 20% a year (Song shi 186; see Taxation and transfers).
* Merchants bought and sold on credit through brokers, and paid distant debts with the state's vouchers.

The ruleset needs a loan as a thing in its own right: a lender, a borrower, a sum, a rate, a term, a security and a rule for default (see What the mechanisms must express).

## Taxation and transfers

Every levy is written as who gives what to whom, on what base, at what rate, when, and how it is collected. In the other medieval sketches the receivers are many: a lord, a church, a town, a prince. Here the receiver is almost always the state, acting through the county, and what varies is the form in which it takes.

### The two-tax

The land tax was collected in two instalments and so was called the two-tax (liangshui).

* Who pays: the household in whose name land is registered. Tenants pay nothing to the state for the land they work; their landlord does.
* Base: the area of land, by its kind and grade. It is a fixed quantity for each mu, not a share of the harvest.
* What: the summer tax was paid mostly in money, silk and wheat, and the autumn tax in grain and fodder. Each prefecture had its own schedule of goods.
* When: "In Kaifeng and seventy prefectures the summer tax was formerly taken in from the fifteenth day of the fifth month to the thirtieth of the seventh", and "the autumn tax from the first day of the ninth month to the fifteenth of the twelfth, later extended by a month" (Song shi 174). Other regions had windows of their own, set by their harvests.
* How: the household delivered its tax to the county's granary and treasury, and village officers were answerable for chasing those who did not (see Service: drafted and hired). The households of officials and other powerful people were entered in a separate register, and the prefecture's second official was charged with making them pay (Song shi 174).

The receipts of 1077 survive (Wenxian tongkao 4): 52,011,029 units in all, 16,962,695 in the summer and 35,048,334 in the autumn. Among them were 17,887,257 shi of grain, 5,585,819 strings of money, 2,672,323 bolts of cloth and 16,754,844 bundles of fodder.

No general rate was found for this sketch, and rates differed from county to county by history as much as by the quality of land. An average can be derived. The registers of about 1080 held 4,616,556 qing (Wenxian tongkao 4), so the tax came to about 3.9 sheng of grain, 9 coins and 7 coins' worth of cloth for each registered mu, worth 35 to 50 coins together at this sketch's prices, against a crop worth 400 to 900 coins. The two-tax itself took 5 to 9% of the crop (derived). The weight came from what was added to it.

The Song history lists five kinds of regular tax (Song shi 174), which between them are the direct levies the ruleset needs:

- the tax on state land, which is a rent;
- the tax on private land, above;
- "the tax of the walled towns: the house tax, the plot tax and the like", a levy on urban property by the bay and the plot. Its rates were not found;
- "the tax on adult males": a poll tax in money or rice on men of 20 to 59, levied in the southern circuits and not in the north;
- miscellaneous levies converted from older dues in kind.

### Surcharges, conversions and purchases

* Delivery elsewhere (zhiyi). "To shift what is owed here and have it paid there, to shift the near and have it paid far, is called zhiyi" (Song shi 174). The state named the depot, which might be a frontier granary hundreds of kilometres away, and the taxpayer carried the grain there or paid a carriage fee instead: 18 coins a dou in one case in Shaanxi and 56 in another in Jingxi (Song shi 174), against a grain price of 50 to 80 coins a dou.
* Conversion (zhebian). "To change what is taken, so that the values correspond, is called zhebian" (Song shi 174). The state demanded a different good from the one on the schedule, at a rate of its own choosing, and the rate was where the extra burden lay.
* Advance purchase of silk (hemai). The state advanced money in the spring against silk to be delivered with the summer tax. By 1070 it was levied with the tax, and households were paying 1,500 coins in place of each bolt (Cheng Hao, in Song shi 175), when a bolt cost 1,000 to 1,300. A purchase had become a tax, and then a money tax.
* Purchase of grain (hedi). The state bought grain for the armies at its own price, apportioned among households by grade. It is the compulsory purchase of the other sketches.
* The charitable granary surcharge, 5% of the tax from 1077 (see Granaries and relief).

In the ruleset a levy in kind therefore carries three parameters the other sketches do not need: the place of delivery, with the carriage at the payer's cost; a list of goods in which it may be demanded and their conversion rates; and the share remitted when the harvest fails.

### Household registration and grades

Every levy below the two-tax rests on the county's registers of households, which were the working core of Song government.

* Host and guest. A household that owned taxable property was a host household (zhuhu); one that did not was a guest household (kehu). In 1080 there were 14,852,684 registered households, of which about 4.74 million, 32%, were guests (Zhongshu beidui, in Wenxian tongkao 11; the split as reported to this sketch).
* Rural grades. Host households in the country were ranked in five grades by their property. Counties measured property differently, by area of land, by the tax paid or by an assessed money value of everything the household owned. The top three grades were the upper households and a small minority, perhaps a tenth to a seventh of the hosts; the fourth and fifth were the rest (estimate, at second hand).
* Urban grades. Households of the walled towns and their suburbs (fangguo hu) were registered apart from the country, hosts and guests alike, and ranked in ten grades, on which the state called for levies and purchases "as need arose" (Wenxian tongkao 12).
* Revision. The registers were revised "every three years in the towns and every five in the country" (Wenxian tongkao 12; the date of that rule was not checked).
* Special categories. Official households, households headed by a woman, households with a single adult man or with none of age, and monasteries were marked as such, and each mark carried an exemption or a reduction.

A household's grade decided which service posts it could be drafted to, how much service money it paid, how much the state would lend it, how much grain or silk the state could make it sell, and where it stood when relief was given. So the ruleset needs a grade as an attribute of the household, set by a periodic assessment of its property under a rule the ruleset gives. The Imperial Rome sketch's census is the same mechanism, used there for a few orders at the top; here it reaches every household.

Households answered in kind. A family about to be raised a grade divided itself into two households, or registered land in the name of an official or a monastery; falsely raising another household's grade was itself an offence (Song shi 173). The ruleset can express the first as a rule that a household near a threshold divides early.

### Service: drafted and hired

Local government below the magistrate was staffed by the households it governed.

Before 1071 the posts were filled by draft from the upper grades in rotation: "the supply masters (yaqian) had charge of government property; the village heads, household chiefs and village scribes pressed for the taxes; the elders, archers and stalwarts pursued thieves", and "each was assigned by the grade of the rural household" (Song shi 177). The posts were unpaid, and the worst of them carried liability. A supply master who escorted tax goods to a depot or kept a government store made good any loss from his own property, and the post ruined rich farmers often enough that households kept themselves poor on paper to avoid it. It is the nearest thing in the period to the liturgies and the magistrates' obligatory spending of the Imperial Rome sketch: an office that costs its holder money, imposed in turn on those with property.

The Hired Service law, tried in the capital region in 1070 and made general in 1071, replaced the draft with a tax and paid men to do the work.

* "All households liable to service pay money according to their grade, called service exemption money" (Song shi 177).
* "Town households of the graded ranks, households without an adult male or with only one, households headed by women, monasteries, and the families of ranked officials, who formerly had no service and now pay, pay what is called service assistance money" (Song shi 177). Official households, women's households, monasteries and households without an adult paid at half rate.
* A surcharge of two parts in ten was added "against flood, drought and arrears", called the surplus (Song shi 177).
* It was collected with the two-tax, in money.

In one year of the mid-1070s the collectors took in 10,414,553 units of service money and paid out 6,487,688 (Song shi 177), and by 1084 the yearly receipts were 18,729,300 strings (Song shi 177). The tax had outgrown its purpose and become one of the state's largest money revenues, two to three times the money collected with the land tax itself. The law was repealed in 1086, when the draft returned, and restored from 1094 (Song shi 178; the years of enactment, repeal and restoration at second hand).

The ruleset expresses the two regimes as one mechanism with a switch: an office that must be filled, either by a household drafted by grade, which loses the holder's labour and bears the office's losses, or by a hired man paid from a levy on all households by grade.

Corvée was separate and was not abolished. Adult men were called out by head count for the dykes of the Yellow River, for canals and for walls, and fed while they worked: 100,000 men a year on the river's defences in 1108, and for single closures 90,000 in 1019 and 38,000 with 21,000 soldiers in 1027 (Song shi 91, 93).

Mutual security (baojia). From 1070 rural households were grouped by tens: ten households a guard, fifty a large guard and five hundred a superior guard, each under a head chosen from its richer members, and every household with two or more adult men, host or guest, gave one as a guardsman (Song shi 192). The guards watched at night, reported crime among themselves and answered for one another, drilled with bows, and from the 1070s took over the pressing of taxes from the old village officers. In 1076 the rolls held 7,182,028 men (Song shi 192). The same grouping by tens stood behind the state's loans.

### State loans

Under the Green Sprouts law of 1069 the county lent money to farmers against the growing crop, from the capital of the Ever-Normal Granaries.

* When: the summer loan was issued in the first month and the autumn loan in the fifth, each repaid with the tax of its season (Song shi 176).
* Rate: two parts in ten for each term, so a household that borrowed in both terms paid about 40% in the year.
* How much: a ceiling by grade. In Hebei a first-grade household could be lent fifteen strings and a fifth-grade household one (Song shi 176). The steps between were not verified for this sketch.
* Security: households were grouped in tens, rich with poor, with a rich household as head and guarantor (Song shi 176).
* Take-up: the law called the loans voluntary. Its critics, and the complaints that reached the court, describe officials with a quota to lend allotting loans by grade to households that did not want them, town households included.
* Yield: Wang Anshi claimed, about 1074, interest of three million strings a year at a cost of 300,000 (as reported to this sketch from the court debates), a fifth of the granaries' capital.

It was repealed in 1086 and restored in the 1090s with the other measures. In the ruleset it is a loan from a corporate actor to households, with a ceiling by grade, a rate for each term, repayment at a tax date, a guarantee by the household's group, and a parameter for whether it can be refused.

### The monopolies

The state took more money from the sale of a few goods than from the land. A monopoly has a good, a zone, a price, and one of four ways of working, and the ruleset needs all four.

* Sale by the state. The state buys the whole output of registered producers at a price it sets and sells it from its own shops. Sea salt in several circuits was run this way: the salt-boiling households of the coast were registered, given quotas and paid by the state, and the price to the consumer was fixed by grade and place at 34 to 47 coins a jin (Song shi 181). What the producers were paid was not found for this sketch; it was a small fraction of the selling price.
* Sale by licensed merchants. A merchant pays the state, receives a voucher for a quantity of the good, collects it at the works and sells it within a set territory. The salt of the Xiezhou lake in the north was sold this way from the 1040s (at second hand), on a yearly quota that rose from 2.2 to 3.3 million strings (Song shi 181). Tea in the south-east was sold under licence after 1059, when "all tea but the wax tea" was freed to trade on payment of a tax (Song shi 184).
* Monopoly of an input. In the capitals the state made the ferment and sold it to licensed brewers at 155 coins a jin (Song shi 185). Kaifeng's 72 licensed houses brewed, and the smaller houses bought their drink from those (Dongjing meng Hua lu 2).
* Franchise. The right to brew and sell in a town or a village market, or to keep a ferry or a market, was let for a term to the highest bidder, who paid the state a fixed sum and kept the rest (maipu). It is the concession of the Imperial Rome sketch and the farm of a revenue of the medieval ones. In prefectural and county seats the state more often ran the winery itself.

Alcohol and ferment were the largest of them: 14,986,196 strings a year about 1050, and 2,123,703 less in the mid-1060s (Song shi 185), so about 12.9 million. Salt is usually reckoned at the same order, and no total for 1080 was found for this sketch. Tea brought far less, but in Sichuan it was monopolised from 1074 for a purpose: an agency bought the crop and traded it on the north-western frontier for horses (Song shi 184; Smith 1991). Alum, and the aromatics of the sea trade, were also the state's to sell.

Each monopoly had a zone. Salt from one source could be sold only in the prefectures assigned to it, and carrying it over the line was smuggling, punished heavily and practised widely. So the ruleset needs, for a monopolised good, the actor that sells it, the price, the producers bound to deliver and what they are paid, the territory, and a share that leaks to illegal trade.

Vouchers joined the monopolies to the supply of the frontier armies. A merchant who delivered grain or fodder to a depot in Shaanxi or Hedong was given a certificate, and "those who deliver in Shaanxi and Hedong take the certificate to the capital", where the Monopoly Goods Bureau paid it in money, in gold and silver, or in an order for salt (Song shi 182). The certificate was worth more than the grain had cost, which was the merchant's reason for hauling it. Certificates were bought and sold at a discount by dealers in the capital, and when the state issued more than its salt and its treasury could meet, the discount grew. The mechanism is a claim on the state: issued for a delivery or a payment in one place, payable in a named good or in money in another, transferable, and worth what the holder expects the state to honour.

### Trade taxes and state trade

* The commercial tax. "Goods carried by a traveller pay what is called the transit tax, twenty coins in each thousand; goods sold by a resident pay the sales tax, thirty in each thousand" (Song shi 186). The transit tax was taken at each station a consignment passed, so its weight grew with distance. Every county seat and town had a station. The tax brought about four million strings a year at the end of the tenth century and about eight million in the middle of the eleventh (Song shi 186). The capital's stations were in the top bracket of the 1077 list, over 400,000 strings, and its tax office took 552,261 strings in 1085 (Wenxian tongkao 14; Song shi 186).
* State trade. The State Trade Bureau, set up in the capital in 1072 with a million strings from the emperor's treasury and 870,000 from the Jingdong circuit, bought goods that visiting merchants could not sell and sold them on credit to the trades of the city at one part in ten for each half year (Song shi 186). It was meant to break the hold of the great wholesalers and to earn interest, and in 1076 it and its fees brought in 1,332,000 strings. Its capital in the capital alone was set at seven million strings in 1077.
* Trade association money: see Trade associations.
* Sea trade. Maritime Trade Offices stood at Guangzhou from 971, then at Hangzhou and Mingzhou, and at Quanzhou from 1087 (Song shi 186). The office took a share of each cargo in kind and bought a further share of the goods the state monopolised, at its own price. The rates quoted in the history are Southern Song: one part in ten in general, and for rhinoceros horn and ivory two parts in ten taken and four more bought. They are borrowed here.
* The tax on deeds of sale: see Tenure.

### Sale of status

The state sold standing, and used the instruments of sale as a kind of money.

* Ordination certificates. No one could become a monk without a certificate, and from the late 1060s the state sold blank ones (at second hand). A price of 120 to 130 strings is quoted for the 1070s and was not verified. The court granted certificates to officials in place of funds: Su Shi at Hangzhou was given a hundred of them, with ten thousand strings and ten thousand shi left from relief, to pay for dredging the lake (Song shi 338). The buyer gained freedom from the poll tax and service for life.
* Ranks. A commoner who gave grain in a famine, or money to the treasury, could be given a low rank, with its exemptions.

Both are a status with a price, sold by the state in a number it chooses, and both let a rich household buy its way out of the levies that rest on commoners.

### The state's revenues and spending

The state is one corporate actor with several treasuries, as in the Imperial Rome sketch. The finance commission, and from 1082 the ministry of revenue, took the two-tax and the old monopolies. The Court of Agricultural Supervision took the revenues of the New Policies: service money, loan interest and franchise money. The emperor's Inner Treasury held a reserve that the other two borrowed from in a bad year.

Each county and prefecture owed fixed yearly quotas of each revenue and forwarded them: grain to the canal, money and silk to the capital or to the frontier commands. A magistrate was judged on meeting his quotas. It is the remittance of the Imperial Rome sketch.

The total for 1065 is recorded: income of 116,138,405 units and spending of 120,343,174 (Song shi 179), in the mixed units of state accounts. The largest money revenues of the following two decades, from the figures above, were alcohol at about 13 million strings, service money at 10 to 19 million, salt at perhaps 10 million (estimate), the commercial tax at about 8 million, the money part of the two-tax at 5.6 million, and loan interest at 3 million.

Spending:

* The army came first. It numbered about 840,000 men in the 1080s (see Military service). A reckoning of the 1060s put the yearly cost of an imperial soldier at 50 strings and of a prefectural soldier at 30, in money, grain and cloth together (Cai Xiang, at second hand), which for the army of the 1080s is about 37 million strings. In the 1040s a minister said that of the state's grain "two parts in three go to the army" (Jia Changchao, as reported to this sketch).
* Officials' salaries, and the stipends of the imperial clan.
* The triennial gifts. "Every third year the emperor sacrifices in person at the suburban altar, and the cost is commonly over five million strings, more than half of it given in gold, silver and silks at a valuation" (Song shi 179); later occasions cost seven and twelve million. Every soldier and official received a share. It is the occasional transfer of the Imperial Rome sketch, on a fixed cycle.
* Payments abroad. The Song paid the Liao 200,000 liang of silver and 300,000 bolts of silk a year from 1042, and the Xi Xia a smaller sum in silver, silk and tea from 1044 (at second hand). They leave to the outside world, and much came back through the frontier markets.
* The Yellow River, the canals and the capital's works.
* Relief.

When money ran short the state had means that no actor in the other sketches has: it could sell more certificates and ranks, issue vouchers beyond the goods behind them, print notes, and cast coins of higher face value. It also paid its soldiers short. Each of these is a deficit rule of the state actor.

### Private transfers

* Rent: half the crop from a share tenant to the landlord, at harvest.
* Interest on private loans of grain and money, due at harvest.
* Gifts to monasteries and temples, for masses for the dead, for buildings and for the feeding of monks; and the costs of weddings and funerals, which the period's moralists thought ruinous.
* Support within a lineage, formalised in a few places as an endowed estate (see Tenure).
* Alms in famine from rich households and monasteries, pressed and rewarded by the magistrate (see Granaries and relief).

There is no tithe. Monasteries lived on their own land and on gifts.

### Corporate actors and their offices

A county seat such as the reference town has:

- the county, the lowest level of the state: the magistrate; in a larger county a vice-magistrate; the registrar, who kept the registers and accounts; the sheriff, with a troop of archers; and a body of clerks and runners, perhaps 50 to 150 in all (estimate);
- the state's revenue offices in the town, each under its own supervisor answerable to the prefecture: the commercial-tax station, the wine office or the holder of the wine franchise, the granary, and a salt shop where salt was sold by the state;
- the county school, with an instructor and endowed land;
- the post station and relay posts;
- the mutual-security units of the town and the villages, with their heads;
- one or two monasteries, each under an abbot, and the temples of the town's gods with their lay associations;
- the trade associations, each under its head;
- perhaps a lineage estate with its manager.

A prefectural seat adds the prefect and vice-prefect with their staff, the prefecture's garrison, the Ever-Normal Granary, the prefectural school and examination hall, and the prison.

Kaifeng, the worked example of a capital, adds:

- the emperor and the palace, with the Inner Treasury;
- the central government: the councillors, the finance commission, the Court of Agricultural Supervision, the ministries and courts, each a consumer of paper, clerks and housing;
- Kaifeng prefecture under its prefect, with two metropolitan counties, the offices of the urban districts, the military patrol that policed the streets and fought fires, and the Street Office;
- the granaries and their supervisors, and the directorate of waterways;
- the revenue offices of the capital: the Monopoly Goods Bureau, which cashed vouchers; the capital tax office; the ferment office; the State Trade Bureau; and the Dianzhai wu, the state's house-letting office;
- the state workshops, the arsenals and the pharmacies;
- the army commands and their camps;
- the Imperial University and the Directorate of Education, which also printed books;
- the office of the imperial clan;
- several hundred monasteries and temples, some with abbots appointed by the court;
- the trade associations, of which there were well over a hundred;
- the hostels of foreign envoys.

The capital had no government of its own in the sense of the other sketches. Its prefect was an official appointed like any other, its districts were administrative, and no body of citizens held any right in it.

Each kind of corporate actor has a rule for its surplus and one for its deficit. The starting rules are estimates:

- The state pays the army and its officials first, then the works that keep the canal and the river, then relief and building. It holds a surplus as stocks of grain, silk and coin in the capital and the prefectures. It meets a deficit by drawing on the Inner Treasury, then by raising conversion rates and surcharges, then by selling certificates and ranks and issuing vouchers, and last by paying its soldiers short.
- A county forwards its quotas before anything else. What it lacks it presses from the households in service posts, and its arrears are a mark against the magistrate.
- A monastery spends on its monks, its buildings and its rites, buys land with a surplus, lends at interest, and in deficit sells ordination places and seeks a patron.
- A trade association passes the state's demands to its members by their means, and has little property of its own.
- A school or a lineage estate spends its rents on its stated purposes in a fixed order, and cannot sell.

## Settlements and their growth

In the other sketches a settlement's rank is the bundle of rights it holds, which its people or its lord got by grant or purchase. Here a settlement's rank is the set of offices the state keeps in it, and its people hold no rights as a body. The state fixed the hierarchy of places. It did not plan how they grew. Inside and around its ranks growth was the work of traders and householders, and the state followed them with a tax station.

### Who decided

* The court made and unmade administrative places. It raised a market to a town and a town to a county, merged counties and reduced them to towns, moved a seat, and named the capitals. Under the New Policies it merged many small counties to save on officials and service posts: Yongle county in Hezhong prefecture, for one, was made a town in 1073 (at second hand). No national count of the mergers, or of their reversal after 1086, was found.
* The founder of a capital. Kaifeng's outer wall was built from 956 under the Later Zhou, the Song's predecessor (Song shi 85). The edict that ordered it had officials first mark out, within the new circuit, the army camps, streets, granaries and government offices, "after which the people may build as they please"; a second let householders on the widest streets take a strip along each side for wells, trees and awnings (Wudai huiyao 26, from memory of the passages, not checked for this sketch). So the state reserved its own ground and the lines of the streets, and laid out no lots. This is foundation without allotment, the reverse of the Roman colony and the bastide.
* Prefects and magistrates. An official held a post for about three years and was judged on revenue, order and works. He built and repaired walls, dykes, bridges, schools and granaries with what he could gather: corvée, soldiers, the labour of the hungry in a famine, a surplus in an account, subscriptions pressed from the rich, and grants from the court. Zhao Bian had Yuezhou's wall repaired as famine relief; Su Shi dredged Hangzhou's lake with relief money and a hundred ordination certificates (see Granaries and relief and Sale of status). The works of a town are a series of such projects, each by a man who then left.
* The army and the canal. A camp took a large block of a town for a walled compound of barracks. A lock, a wharf or a transfer granary made a town where there had been a landing. On the north-western frontier a fort came first and its market after.
* Shopkeepers and householders. They made the commercial street. They opened shop fronts in what had been blank ward walls, built stalls, awnings and upper storeys out over the public way, and traded after dark (see The end of the ward system). They built along the roads and waterways outside the gates until the suburb was a second town.
* Country traders. A market met at a crossroads, a ferry or a temple gate on fixed days. A shop or two and an inn stayed between market days, and someone bid for the wine franchise. When the trade was worth taxing, the state set a station there.
* Monasteries. A great monastery's courts were market space, as at Xiangguo si, and monks raised money for bridges, wells and ferries as works of merit.
* Owners of rental property: the state's own letting office in the capital, officials, monasteries and rich commoners, who built rows of bays to let (see Who owned urban property).

### The end of the ward system

The capital of the Tang, Chang'an, was laid out and run as a set of enclosures (Twitchett 1966; Heng 1999). It was divided into about 110 wards, each within its own wall, whose gates shut at dusk to the beating of drums and opened at dawn; to be in the avenues at night was an offence. Trade was confined to two walled markets under officials, open from noon to before dusk, in which each trade had its row. A house of ordinary rank could not open a door onto an avenue.

Kaifeng in this period had none of that, and nobody had decreed its end.

* In 965 the first Song emperor ordered that in the capital "before the third drum of the night, people in the streets are not to be stopped" (Changbian 6).
* The drums fell silent. Song Minqiu, writing in the 1070s, recalled that the capital once "set drums in small towers on the streets, to give warning of dusk and dawn", and that "for two decades the sound of the street drums has not been heard" (Chunming tuichao lu 1).
* Building over the street was an old fight that the state mostly lost. About 1000 an official, Xie Dequan, was ordered to widen the capital's "narrow and cramped" streets; he began by pulling down the mansions of the powerful, and "the outcry was general" (Song shi 309). Later orders to clear encroachments are reported for 1012 and after, and by the 1080s the state is said to have charged a fee for encroachment in place of demolition (both at second hand, not verified).
* By Meng Yuanlao's time shops, cookshops and wine halls lined every main street; the night market ran to the third watch and reopened at the fifth; and the old wards survived as the names of neighbourhoods (Dongjing meng Hua lu 2, 3).
* Administration moved to a new unit, the district (xiang 廂). In 1021 the ten districts inside the walls held 97,750 households, and there were nine more outside the wall (Song huiyao, bing 3, as tabulated in the secondary literature; at second hand). Order was kept by patrol posts, not ward gates: "in every ward and lane, about every three hundred paces, there is a military patrol post, with five soldiers" (Dongjing meng Hua lu 3).

In the simulation's terms the change is in four rules of a district, each of which was one thing under the Tang and the other under the Song:

- access: enclosed, with gates shut at night, or open at all hours;
- frontage: selling allowed only inside an official market, or on any street;
- hours of trade: fixed by officials, or the seller's choice;
- policing and revenue: gatekeepers and market officials with fees, or patrol posts and a tax on trade wherever it happens.

Who gained and lost is clear enough. Shopkeepers gained customers and householders gained space. The state lost its easy control of movement at night and gained a far larger taxable trade, and its commercial tax and its monopolies of alcohol and tea depended on the open street. Traffic and safety lost: a street narrowed by stalls was slower, and a city of timber shop fronts and night lamps burned more easily, which is why the patrol posts were also fire posts (see Water and public works).

The reference town had wards in name only. A county seat of the period was a walled or unwalled compound of government buildings with a street of shops leading to its gate and its landing.

### Stages of standing

Each stage is a set of offices, and so of salaried officials, clerks, soldiers and buildings that the state places in a settlement. None was reached by size alone, and none could be bought by the inhabitants.

- Village. Households under their mutual-security heads, with no official and no office.
- Rural market. A place where a periodic market meets. Its only mark of standing is a franchise let by the state, for wine or for the market's dues.
- Town (zhen). "Towns are set up in places under a county where people and hearths are dense, with a supervising official, who has charge of fire precautions and may also have charge of the wine and commercial taxes" (Song shi 167). A town has a tax station, usually a wine office, and no magistrate, court or school.
- Fort. On the frontiers, a walled post under a military officer, with a market and military farms.
- County seat. The magistrate, registrar and sheriff, the county's registers, court, jail, granary and school. Counties were graded by their registered households: 4,000 and more, 3,000 and more, 2,000 and more, 1,000 and more, and under 1,000, with the counties of the capitals in two grades above them (Song shi 158). The grade fixed the staff, and the magistrate's salary followed the household count, from 10 strings a month to 20 (Song shi 171). The reference town is a county seat of a middle grade.
- Prefectural seat. A prefect and vice-prefect with their staff, a garrison, the Ever-Normal Granary, the prefectural school and examination hall. Prefectures came in four kinds: the ordinary prefecture, the superior prefecture, the military prefecture, and the directorate, a small unit around a mine, a mint or a salt works.
- Circuit seat. A prefectural seat in which the circuit's fiscal, judicial and other commissioners were stationed.
- Capital. There were four, of which Kaifeng was the working one. In 1122 the empire had 26 circuits, 4 capital prefectures, 30 superior prefectures, 254 prefectures, 63 directorates and 1,234 counties (Song shi 85). Towns numbered something like 1,800 (at second hand).

A settlement moved up or down by a decision of the court, on the report of the officials of the place, and the grounds were its registered households, its tax receipts and its use to defence or transport. A place could also grow without rising. A town on a waterway might out-trade its county seat and remain a town with one supervising official, the counterpart of the Late Medieval England sketch's cloth township; Shiba (1970) gives cases (at second hand).

So the ruleset expresses a stage as a set of offices that the state staffs and pays for, with thresholds in registered households and revenue that make the state willing to grant it, and no price. Its people gain a court, a school, a granary and a market for what the officials and soldiers spend; they also gain a tax station.

### Conflicting interests

* The court against encroachers. Clearing a street meant pulling down the property of people with influence, as Xie Dequan found, and the state's settled answer was to tolerate and tax.
* Revenue against welfare. A magistrate was graded on his quotas, and a county's people on what was left. The Green Sprouts loans show it most plainly: an official with a quota of loans to place lent to those who did not want to borrow.
* The state as lender and trader against private lenders and wholesalers. The reformers held that the rich who lent grain in the spring and cornered goods in the capital took what belonged to the state and the poor; their opponents held that the state was competing with its own people for profit. The argument ran through the whole period and decided which institutions a place had.
* The trades against the offices that bought from them, which is what the exemption money of 1073 settled.
* Upper households against service. Those liable to the ruinous posts hid property, divided their households, or bought rank.
* Tax stations against trade. Merchants chose routes by the number of stations on them, and a town's supervisor wanted trade to pass his station and no one else's.
* Upstream against downstream. Mills and irrigators took water the canal's boats needed; landowners who drained a lake for paddy took the water of the fields below; and the choice of which course to hold the Yellow River to decided which prefectures it would drown.

## Military service

The Song kept a standing, paid, long-service army, as Rome does in the Imperial Rome sketch, and no one owed military service by tenure. The obligations of the medieval sketches, host service and the summons, have no counterpart. What the ruleset needs is the army as a body of people the state feeds and pays, and the militia that the New Policies added.

* Numbers. The rolls of the 1040s held 1,259,000 men, of whom 826,000 were in the imperial army. Shenzong's government cut them: the imperial army was 568,688 in the 1070s and 612,243 in the 1080s, and the prefectural army 227,627 at the end of the 1080s (Song shi 187, 189).
* Two armies. The imperial army (jinjun) was the fighting force, based in the capital region and rotated to the frontiers. The prefectural army (xiangjun) was "seldom drilled, and for the most part only gave labour": on construction, in the state's breweries and workshops, on the canal boats and the roads, at bridges, post stations, horse pastures, dykes and weirs (Song shi 189). It is a standing labour force of the state, and much of what the other sketches do by corvée or by contract the Song did with it.
* Recruitment. Men volunteered for a bounty, or were enlisted from among the hungry in a famine, or were sentenced to the army for a crime (Song shi 193). A recruit was tattooed and served until he was too old. The ruleset's recruitment takes men from households at a rate that rises with dearth.
* Camps. A unit and its families lived in a camp kept by the state. The quota for the capital region was 62,000 men in 1070 (Song shi 187), and far more had been quartered there earlier in the century (Kubota 2007, at second hand).
* Pay and supply. Pay is under Wages. In the capital the army was fed from the tribute grain. On the northern and north-western frontiers it was fed by three means at once: taxpayers ordered to deliver their grain there, grain bought by compulsion, and grain brought by merchants for vouchers (see Surcharges, conversions and purchases and The monopolies).
* The militia. The mutual-security guards drilled under their heads and were meant in time to replace part of the paid army; 7,182,028 men were on their rolls in 1076 (Song shi 192). In the simulation a guardsman stays in his household and owes days of drill and nights of patrol, which is a labour levy.
* Horses. The Song lacked pasture and horses. The state's herds held 153,600 in 1069 (Song shi 198). From 1072 a household in the capital region or five northern circuits could keep a horse for the state, or two if it was rich and willing, in return for relief from other dues, up to 3,000 horses in the capital region and 5,000 in the circuits (Song shi 198); the household made good a horse that died. On the north-western frontier the Tea and Horse Agency bought 15,000 and then 20,000 horses a year from the peoples of the Tibetan border, at a cost of 500,000 strings, with Sichuan's tea (Song shi 184; Smith 1991).
* Arms. Weapons were made in the state's arsenals. Private households could keep bows, swords and short spears, and not crossbows or armour (from memory of the code, not checked for this sketch).
* Policing. In the capital the streets were patrolled and fires fought by soldiers at their posts, not by householders in turn. In the country the mutual-security guards kept the night watch.
* Frontier forts. In the 1070s to the 1110s the state pushed its north-western frontier forward by building walled forts, each with a garrison, a market and fields worked by soldiers or settlers, and several became counties.

The standing army is an institutional household with recruitment, as in the Imperial Rome sketch. The militia's drill and watch are a labour levy. The horse scheme is a duty to keep an animal for an actor in return for remission of a levy, with liability for its loss.

## Water and public works

### Wells, canals and carried water

* Most households in a northern town drew from wells, and the rest bought water from carriers or took it from a river or canal. The sketch keeps the other sketches' starting value of one public well for every 200 to 400 people (estimate).
* Kaifeng stood on a plain crossed by four canals: the Bian, the Huimin or Cai, the Guangji or Wuzhang, and the Jinshui. The first three carried boats. The Jinshui, a small clear stream, was the city's water supply. In 1009 it was led through the city in a brick-lined channel past the palace, and "square wells were made at intervals, from which government buildings and private houses could all draw", before it ran out into the moat; "the capital found it convenient" (Song shi 94).
* In the drought of 1046, when "many of the people died of the heat", the prefecture was ordered to dig wells in the parts of the city far from an official well, and "in the eight districts 390 wells were dug" (Changbian 158).
* Carried water was an organised trade, each carrier with a set of streets as his own, and there were men who cleaned wells for a living (Dongjing meng Hua lu 3).
* The reference town has wells, and the canal for washing, animals and boats.

The ruleset needs no aqueduct network of the Roman kind. A channel that feeds public draw-points along its course is a facility with a capacity, as a conduit is in the Late Medieval England sketch.

### Drains, streets and waste

* The capital's ditches were dredged every spring, each stretch by those whose property fronted it, and in 1006 it was noted that "powerful families and great houses" did not do their share promptly (Song shi 94).
* A Street Office under the prefecture kept the roads, with a force of soldiers, who also swept and watered the route before the emperor went out (Dongjing meng Hua lu).
* Streets were of rammed earth, with drains at the sides. The Imperial Way from the palace gate south was "about two hundred paces wide", some 300 m, with covered galleries down both sides (Dongjing meng Hua lu 2). It was a processional space and a market, not a road.
* Waste. In the rice country night soil was carried out and sold (see Goods). No description of privies, cesspits or their emptying in Kaifeng was found for this sketch, and the contamination parameters are borrowed from the other sketches (estimate).

### Fire

Kaifeng had a fire service, as Rome has in the Imperial Rome sketch and as the towns of the medieval sketches do not. Meng Yuanlao describes it (Dongjing meng Hua lu 3):

- a patrol post about every three hundred paces, some 470 m, each with five soldiers, who patrolled at night;
- watchtowers of brick on high ground, "with a man on top keeping watch", and at the foot of each a barracks of "more than a hundred soldiers";
- stores of equipment at each tower: "large and small buckets, sprinklers, hemp swabs, axes and saws, ladders, fire forks, great ropes and iron grapples".

A grid of posts 470 m apart over the 53 km² inside the outer wall is about 240 posts and 1,200 men, and with ten to twenty towers the service comes to 2,000 to 3,000 soldiers, two to three for every thousand residents (estimate). The Imperial Rome sketch's vigiles are four to eight.

Building in timber, the open shop front and the night market made fire the capital's chief hazard, and the state's rules on what a commoner's house could be (see Classes) limited its size and not its material. The reference town has no fire service beyond the sheriff's men and the neighbours.

### Walls and gates

* Kaifeng had three circuits. The palace city was 5 li round. The old city was 20 li 155 bu, about 11.5 km. The new, outer city, built in 956 at 48 li 233 bu and enlarged later, was 50 li 165 bu, about 28 km by the measures of this sketch and about 29 km by excavation (Song shi 85; the excavated figure at second hand). Its moat was "more than ten zhang wide", over 30 m, and its gates were each closed in by a barbican of three layers (Dongjing meng Hua lu 1). The canals entered and left by water gates, which were closed at night with iron-clad grilles.
* Walls were of rammed earth, faced with brick only at gates and in the richest cities. Rain slumped them, and they needed regular repair. Zhao Bian's repair of 4,100 zhang at Yuezhou took 38,000 days of labour, about three days of work for each metre (derived).
* Many county seats in the interior had low earth walls or none in this period (estimate; the evidence is patchy). The reference town has an earth wall about 2 km round with four gates.
* A gate is a gateway with a tax station at or near it.

### The canal and the river

The two largest public works of the north had no counterpart in the other sketches. Both were the state's, and both took labour by the tens of thousands every year.

* The Bian Canal. It drew its water from the Yellow River, whose silt raised its bed, so that the intake had to be re-cut each year and the banks raised. In 1078 "the mouth of the Bian was opened and closed each year, the dykes repaired, and boats passed for barely two hundred days" (Song shi 94). The work of 1079 that fed it from the Luo River took 45 days and a new channel of 51 li, about 29 km.
* The Yellow River. It ran above the plain between dykes, and when it broke them it took a new course. In 1048 it broke out at Shanghu through a gap 557 paces wide and turned north across Hebei; in 1077 a breach flooded 45 prefectures and counties and ruined over 300,000 qing of fields, about 1.75 million hectares; in 1099 it broke again and its eastern branch dried (Song shi 91–93; Zhang 2016). Holding it took a standing organisation, the directorate of waterways, a yearly call of labour, 100,000 men in 1108, and a yearly levy of brushwood and straw for fascines (see Goods).

In the simulation a dyke is a work with a yearly upkeep in labour and materials, charged to the state and drawn from the rural units along it, and its failure is a hazard that removes the harvest and the people of the units it floods and sends them to the towns as refugees.

### Bridges, granaries and schools

* Bridges in the capital were the state's. The Qingming scroll's bridge is a single arch of interlocked timbers, without piers, so that boats could pass under it; Meng Yuanlao describes several of the kind on the Bian. Elsewhere bridges were built by magistrates, by monks and by subscription, and a ferry was let as a franchise.
* Granaries, the county school with its temple, the post station and the examination hall are the other standing works of a town, each kept by the office that uses it.

## Demography and health

All rates here are estimates. The Song state counted households carefully, because households were what it taxed, and people hardly at all. No source of the period gives ages at death for a whole population.

* Registered population. The registers held 20,264,307 households and 45,324,154 "mouths" in 1102 (Song shi 85). About 2.2 mouths a household cannot be whole families. Most historians read the mouths as the males, or the adult males, whom the state counted for service, and multiply the households by about five, which gives about 100 million people at the end of the period (at second hand, from summaries of that debate). The sketch starts at a mean household of 5.0, within a range of 4.5 to 5.5.
* Growth. Households rose by about 1.4% a year between 1080 and 1102 on the registers' own figures. Part of that is better registration. The sketch starts natural growth in the country at 0.5 to 1% a year (estimate), which is the reverse of the Late Medieval England sketch's falling population and faster than anything in the High Medieval France sketch.
* Who was counted. An adult male (ding) was a man from 20 to 59: "a male of twenty is an adult, of sixty is old" (Song shi 174). Service and the southern poll tax fell on men of those ages.
* Marriage. The statutes allowed marriage at 15 for a man and 13 for a woman. Among the families whose epitaphs survive, women married in their late teens and men a few years older (Ebrey 1993, at second hand). Nearly all women married. A rich man could also keep concubines and maids, and some poor men did not marry. The sketch starts at a median of 18 for women and 22 for men (estimate).
* Family form. Sons divided the property equally at or after the parents' death, so a household was a couple and their children for most of its life, with a spell of two or three generations together. The law forbade division while the parents lived.
* Fertility and infanticide. Poor families in parts of the south limited their children by killing the newborn. Su Shi wrote that country people around Ezhou "as a rule raise only two sons and one daughter, and kill any beyond that" (letter to Zhu Shouchang), and the same was reported of Fujian (Song shi 173). The ruleset expresses it as a parameter of a region: a cap on surviving children for households below a level of means, falling more on girls.
* Mortality. The sketch starts life expectancy at birth at 25 to 32 years, with 25 to 30% of children dying in their first year (estimate, borrowed from the model life tables used in the other sketches; no Song data support a closer figure).
* Epidemics. Epidemics followed famine and crowding. Su Shi put the dead of the famine and epidemic of 1075–76 in the Liangzhe circuit at over 500,000 (memorial of 1090), and wrote of Hangzhou that as a meeting place of land and water routes it always lost more to epidemics than other places (Song shi 338). Relief itself spread disease: Fu Bi held that gathering the hungry at gruel kitchens "is called saving them and in fact kills them" (Song shi 313). There was nothing like the recurring plague of the Late Medieval England sketch. Starting values: an epidemic in a given town with probability 0.05 a year, and 0.2 in a year when refugees are gathered there, raising mortality by 10 to 30% for a season (estimate).
* Regional disease. The far south was held to be deadly to northerners, from what the period called miasma and what was largely malaria. It is a property of place, as in the Imperial Rome sketch.
* Cold. Kaifeng's winters killed the poor in the streets, and the state's winter shelters, described under Granaries and relief, were aimed at that.
* Towns were deadlier than the country. The sketch keeps the other sketches' premium of 10 to 30% (estimate, borrowed).
* Migration. Most people were free to move, and many did. A household that settled in a new place was registered there as a guest household, and the state offered tax holidays to those who took up vacant land. The capital drew officials and their families on rotation, soldiers, merchants, craftsmen, entertainers, servants, several thousand examination candidates every third year, and in bad years refugees from the north, whom the state fed, sent home or enlisted (see Granaries and relief and Military service). The ruleset draws migrants from rural units as the other sketches do, and adds refugees: a rural unit struck by flood or drought sends whole households to the nearest town that is giving relief.

For calibration, the ruleset should let a rural population grow slowly over decades, and hold Kaifeng's level only with migration and with the people the state posted there.

## Numbers for plausibility and generation

* Kaifeng's population. No count of people survives. The registers of 1021 give 97,750 households in the ten districts inside the walls (see The end of the ward system), about 490,000 people at five to a household, without the soldiers, the palace, the officials, the clergy or the nine districts outside. Kaifeng prefecture as a whole, sixteen counties, had 261,117 registered households in 1102 (Song shi 85). Kubota (2007, at second hand) puts the city and its suburbs at over 1.4 million in the middle of the eleventh century, most of them soldiers and their families, and at about 1.2 million in the 1100s; other estimates run down to about 800,000 (from memory of the literature, not checked for this sketch). The sketch starts at a million, which is inside that range and is the design's supported maximum.
* Density. Of the 1021 households, about 32,550 were in the old city, some 8 km², and about 65,200 in the ring between the old and new walls, some 45 km²: about 200 registered people a hectare in the old city and 70 in the ring (derived). With the camps and the growth of the following century, the sketch starts the capital at 120 to 150 people a hectare inside the outer wall, and more than 200 in the old city (estimate). The reference town's wall encloses about 25 ha, a quarter of it taken by the government compound, the granary, the school and the monastery, and holds about 800 households, with 400 more along the canal outside: 100 to 160 people a hectare (estimate).
* Counties. The empire's 20.26 million households of 1102 lay in 1,234 counties, about 16,000 households a county (derived). The reference town's 1,200 households are 6 to 10% of their county's.
* Rural density. A parameter of each rural unit. The plain around Kaifeng and the lower Yangzi delta held perhaps 80 to 150 people per km², and the hills of the south and the north-west a tenth of that (estimate).
* A northern smallholding. A household with 40 mu, 2.3 ha, of wheat and millet at one shi a mu harvests 40 shi, worth about 17,000 coins. Seed takes 2 shi and the household's food about 25, leaving 13 shi, worth about 5,500 coins. The two-tax at 45 coins a mu takes 1,800, service money a few hundred, and the interest on a spring loan of 3 strings 460: about 2,700 coins, half the surplus and a sixth of the crop. Salt for five takes 1,600 of what is left (all derived from this sketch's figures). The household's silk, its vegetables and its winter labour are what it lives on beyond that, and a harvest a third short leaves it nothing to pay with.
* Tenant holdings. A tenant paying half the crop needs about 56 mu of such land to feed the same household, and more than one family could work with a single ox, which is why northern tenants also hired out their labour (derived). In the lower Yangzi, 30 mu of paddy at 1.5 shi of rice a mu gives 45 shi; the tenant's half, less seed and 16.6 shi of food, leaves about 4 shi.
* The reference town's food. Its 6,000 people eat about 1,400 tonnes of unhusked grain a year, the taxed and marketed surplus of about 2,300 smallholdings, a sixth of the county's farms (derived).
* The canal's traffic. Six million shi in boats of 300 to 400 shi is about 17,000 boat-loads a year. At four round trips that is about 4,300 boats, and over a season of 200 days about 85 laden boats pass the reference town each day, with as many returning (derived).
* Rations. The capital region's quota of 62,000 soldiers, at 2 shi a month each, draws about 1.5 million shi a year, a quarter of the canal's quota (derived).
* Trade. The capital tax office's 552,261 strings of 1085, at 2 to 3%, imply taxed goods worth 18 to 28 million strings a year. A million people living as the labourer's household above spend about 7 million (derived).
* Housing. A million people in households of five, at three bays each, occupy about 600,000 bays (estimate), of which the state's letting office held 2 to 4%.
* Plots and frontages. A shop front is one to three bays, 3 to 12 m. Plots in a commercial street are narrow and deep, with the shop on the street, a yard behind, and rooms behind that (estimate from the Qingming scroll and the bay sizes above).
* Streets. In Kaifeng the Imperial Way was about 300 m wide; the sketch takes other main streets at 20 to 40 m before encroachment and 10 to 20 after, and lanes at 3 to 6 m (estimate). The reference town's main street is 8 to 12 m wide.
* Buildings. Timber frames on rammed-earth or brick footings, with walls of wattle, earth or brick and roofs of tile, or of thatch for the poor. Houses are of one storey. In the capital the great wine halls had two and three storeys (Dongjing meng Hua lu 2). The building manual Yingzao fashi gives the timber, tile and labour for official buildings by grade, and the ruleset can take its building recipes from it.
* Households per building. In the capital, one household to a bay or two in rented rows, and one to a courtyard for the better off; in the reference town, one household to a house.
* Soldiers. In a county seat, 50 to 150; in a prefectural seat, several hundred to a few thousand; in the capital region, 62,000 by the quota of 1070, and at this sketch's estimate 2,000 to 3,000 of them on fire and patrol duty.
* Occupations. For the reference town, per 1,000 people: about 2 to 3 grain shops, 5 to 10 cookshops and food stalls, 3 to 6 wine houses, 2 to 4 tea houses, 1 to 2 inns, 2 to 3 butchers, 1 to 2 smiths, 3 to 5 cloth shops and tailors, 3 to 6 building craftsmen, 1 druggist, 1 pawnbroker, 10 to 20 porters, boatmen and trackers, 8 to 25 clerks and runners, and 3 to 8 monks and priests (estimate).

## What the mechanisms must express

These are the candidate mechanisms the sketch implies. The first two lists take the mechanisms of the Late Medieval England sketch, numbered as they are there, and those of the Imperial Rome sketch, named as they are there, and say what this ruleset does with each. The third list holds what none of the three earlier sketches has. Each new mechanism has a judgement of whether it looks general or specific. They are input to deriving the mechanism set, not decisions.

The comparison in a sentence: this ruleset needs very little of what the High Medieval France sketch added to the Imperial Rome sketch, most of what the Imperial Rome sketch has, and a set of mechanisms for a state that lends, trades, issues paper and changes its own rules.

Shared with the High Medieval France and Late Medieval England sketches:

1. Calendar with movable feasts. Becomes a lunisolar calendar: months of 29 or 30 days begun by a table or a rule, an intercalary month in about seven years of nineteen, festivals and tax dates fixed to lunar dates, and the farming year fixed to the solar terms. The other three calendars are solar, and a movable Easter does not cover this. Every dated rule has to say which reckoning it follows.
2. Fast days and dietary substitution. Not used.
3. Money of account. Units of coin, hundred and string, in which the hundred is a count of coins that depends on who pays and in which trade: 77 for the state, and 75, 72, 68 and 56 in different markets. The other sketches' units stand in fixed ratios.
4. Share of harvest in kind, taken at the field. Used for rent only (see 16). There is no tithe, and the state's levy is not a share.
5. Fixed money due on a parcel. The two-tax is a fixed due on a parcel by its kind and grade, and the house and plot taxes are the same in a town. But it is owed in several goods, in two instalments each with a window of dates, and carries a place of delivery, a conversion into other goods at the receiver's rate, and a remission by assessed loss. The Imperial Rome sketch's levy in kind is nearer to it than the medieval rent.
6. Charge on a change of holder. The tax on a deed of sale. No entry fine, heriot or relief. Adds a right of first refusal for kin and neighbours, and the conditional sale, in which the seller may buy back at the same price within a term.
7. Monopoly facility with fee in kind. Not used. Mills and presses were private. The state's monopolies are of goods (see 44).
8. Labour levy. Corvée on dykes, canals and walls by count of adult men, fed by the receiver; the militia's drill and night watch. Adds a levy that is an office (see 47).
9. Status of person with incidents. Seven statuses, none hereditary. Adds entry by examination, by enlistment for life, by a certificate bought from the state and by a contract for a term; a status that halves a levy instead of removing it; and a status that lapses with its holder.
10. Apportioned lump-sum levy. Every revenue has a quota for each county. Inside the county the load is shared by household grade and not by a community's own assessment.
11. Per-load toll at a point. Becomes the transit tax, 2% of value at each station passed.
12. Ad valorem tax on sales. The sales tax of 3%, collected at a station in every town.
13. Farm of a revenue. The franchise of a wine shop, a ferry or a market, let for a term to the highest bidder against security.
14. Craft guild. The trade association has a head and a membership by occupation, and none of the European guild's powers: no control of entry, no monopoly, no status conferred. What it has instead is a duty to supply an outside actor at that actor's price, which can be commuted to money. The guild mechanism needs each of its powers to be a separate switch, and needs this duty.
15. Rente. Not found. The conditional sale does part of its work.
16. Lease and share tenancy. The tenure of a third of rural households: half the crop, or a fixed rent in grain. Adds a parameter for whether the tenant may leave.
17. Market regulation. Off: no required market, no hours, no assize. A licensed broker answers for the tax on a wholesale bargain. Where and when goods may be sold is a rule of the district (see 50).
18. Dearth response. The fullest of the four sketches, and a procedure run by one actor: remission by inspected loss, sale from stock below the market, a list of those fed free, hire on public works, pressed sales by the rich with rank as the reward, and enlistment of refugees.
19. Alms. Small beside the state's relief, and often given at the magistrate's urging.
20. Institutional household. The army camp with its families, the palace, the government compound, the University, the monastery, the state workshop, the poorhouse, the infirmary and the post station. Adds an institutional household whose members are a labour force the keeper can assign to any work, as the prefectural army was.
21. Carriage monopoly. The state's own fleet on the canal, and merchants licensed to carry salt within a zone.
22. Jurisdictional patchwork. Not used. One law and one hierarchy of offices covered every place. A ruleset must be able to have a town that is under a single jurisdiction and is not itself a corporate actor.
23. Military levy. Not used. The army is hired for life (see Recruitment below).
24. Compulsory purchase. Grain and silk bought by quota from households by grade, and goods from the trades. Adds payment in advance, payment by voucher, and the drift by which a purchase becomes a tax when the price stops being paid.
25. Requisition. Private boats hired for the tribute grain, and carts and porters for the armies.
26. Common right. Not used. Waste and water were open to all until someone reclaimed them.
27. Social class. Seven classes. A cap on the building and dress a status may have, as in the Late Medieval England sketch.
28. Itinerant household. The examination candidates every third year, and officials on rotation, who are resident for a term.
29. Foundation. The capital's outer city, in which the founder reserved sites for the state and the lines of the streets and allotted no plots; and the frontier fort with its market.
30. Grant of standing. Made by decree on a place's registered households and revenue, never bought, and revocable by merger. What is granted is a set of salaried offices, and the grantee is no one: the people of the place are not a party to it.
31. Change of plot. Adds building out into the public street, tolerated and then charged for, and the building of rows of bays to let.
32. Customs duty. At the seaports, a share of each cargo in kind, with a further share bought by compulsion.
33. Public stockholding. Central here. The Ever-Normal Granary has a fund, a buying rule and a selling rule; the capital's granaries and the canal's transfer granaries are a buffer between provinces and years. Adds a stock that can be lent out and so not be there when it is wanted.
34. Endowed trust. The lineage estate, school land, and relief houses endowed by the state from the property of households that died out.
35. Bequest rule. Equal shares for sons, a dowry for daughters, and the state as the heir of last resort. Adds the division of a household before death, as a response to a levy by grade.
36. Wage ceiling and compulsory service. Not used.
37. Rural industry by putting out. The state's advance of money against silk is the nearest case, with the state as the merchant.
38. Land use of a rural unit. Dry field, paddy, mulberry and waste, with reclamation of marsh for paddy, paddy that depends on the upkeep of a work, and a share of land that carries a second crop.
39. Labour withheld. No evidence either way.
40. Sale on credit. The State Trade Bureau's sales to the trades, at interest, against property or guarantors.
41. Retaining fee. Not used.
42. Epidemic by gateway. Adds a cause inside the settlement: an epidemic among refugees gathered for relief.
43. Droving. Pigs to the capital and horses from the frontier.

From the Imperial Rome sketch:

- Market interval, festival days, daylight hours. All used. Rural markets met on fixed days of the month or of the sixty-day cycle, and the state's work norms change with the season. Adds trade at night, so a market's hours are not bounded by daylight.
- Order, status transition, ruler. The nine ranks are an order entered by examination, by a kinsman's privilege or by purchase, where Rome's are entered by census and office. The emperor and palace are placed as in that sketch.
- Census. Rome's census sorts a few households at the top into orders. Here a register grades every household every three or five years, and the grade sets its levies, the offices it can be drafted to, the loan it is offered, the grain the state may make it sell and its place in relief. Households respond by dividing or by hiding property.
- Trade in persons, terms of hire. Servants and concubines enter a household by a contract for a term, through a broker, for an advance. There is no sale of persons in the market.
- Entitlement. Two forms: the relief list, which opens when a famine is declared and closes at harvest; and the ration that is part of a soldier's or official's pay. The second is how the tribute grain reaches the capital's market, since ration-holders sell what they do not eat. Rome's dole goes to a fixed list of citizens.
- Occasional transfer. The gifts of the triennial sacrifice.
- Public stockholder, price intervention. See 33.
- Levy in kind, direct levy, remittance. The two-tax, and its forwarding by quota. The tribute grain is Rome's annona with a relay: staged carriage between transfer granaries, a state fleet with a season and a number of trips, and a purchase fund that covers one province's shortfall from another's surplus. The relay's removal in 1104 shows that the buffer is a parameter that can be set to nothing.
- Levy on transactions. The commercial tax (see 11 and 12).
- Levy on succession, entry fee, elections. Not used.
- Concession and direct collection. Both, chosen by the size of the place: the state ran the winery in a county seat and let it in a village.
- Works contract. Not used. The state built with soldiers, corvée and men hired at its own rate, to written norms of labour for each task.
- Recruitment, discharge settlement. Recruitment by bounty, from famine relief and by sentence. There is no discharge, and so no settlement.
- Compulsory purchase, requisition, foundation, grant of standing, plot change, institutional household. See the numbered list.
- Obligatory spending by officers. The drafted supply master, who made good losses from his own property, is the same thing imposed on commoners by grade and without honour (see 47).
- Benefaction. Rare. Public works were paid from public funds by officials on short terms.
- Tenure chain, rural letting, vacant property decree. Simple: owner and tenant, with land of an extinct household passing to the state and tax holidays for those who take up vacant land.
- Water network, cistern. A channel with public draw-points, and wells. No aqueduct.
- Carriage tariff. Borrowed from the Tang code. Carriage restriction: none found.
- Building rules. Limits on a house by the owner's status, not by its material.
- Gateway seasons. The canal ran for about 200 days a year.
- Seasonal and local disease, migration pull. Used.
- Fire watch. A standing force of soldiers at posts and towers, as Rome's is.

Not in the other three sketches:

44. State monopoly of a good. An actor has the sole right to sell a good in a zone. Parameters: the good; the zone; the form, which is sale from the actor's own shops, sale by merchants who buy a licence for a quantity, sale of a necessary input to licensed makers, or a franchise; the producers bound to deliver and what they are paid; the price; and the share that leaks to illegal trade. The gabelle in the Late Medieval England sketch is one corner of it. Probably general.
45. Claim on the state. A paper given for a delivery or a payment at one place and redeemed at another in money or in a named good. It is transferable and trades at a discount that grows with the amount outstanding. The salt voucher is the main case. The ordination certificate is another: a status in blank, issued in numbers the state chooses, with a market price. Parameters: what earns it, what redeems it and where, the amount issued, and how the discount is set. Nothing in the other sketches is like it, and the design has no holding that is neither a good nor money.
46. Money made inside the system. A mint turns copper, lead, tin, charcoal and labour into coin; an office issues notes against a reserve for a term; the state casts coins of a face value above their metal. The design has money enter and leave only through the outside world. This ruleset needs either a mint as an establishment whose product is money, or a rule that treats minting and note issue as the state's dealings with the outside world, and it needs a second money with a decreed rate for the iron-coin circuits. Specific to this ruleset among the four, and a question for the design.
47. Office by draft or by hire. A post that must be filled in every unit of government. It is filled either by a household drafted by grade in rotation, which gives the holder's time and is liable for the office's losses, or by a hired man paid from a levy on all households by grade, with a reduced rate for some statuses. Parameters: the posts, who is liable, the liability, the rates. The medieval sketches have labour dues commuted to money, and Rome has costly offices; this joins the two. General in form.
48. Loan to households. A corporate actor or a household lends money or grain. Parameters: who may borrow and how much, here by grade; the rate for a term; the dates of issue and repayment, here those of the tax; the security, which is land, a pledge or a group's guarantee; whether the loan can be refused; and what default costs, which is how land moved from smallholders to the rich. The other sketches have the rente and the sale on credit and no loan with a term and a default. General.
49. Mutual-responsibility group. Households grouped by tens under a head, in tiers. The group keeps watch, reports its members, guarantees their loans and taxes and supplies militiamen. Parameters: sizes, how the head is chosen, what the group answers for. Probably general.
50. Rules of a district. Whether a district is enclosed and shut at night, whether goods may be sold on any frontage or only in a market, the hours of trade, and how it is policed. The Tang capital and the Song capital are the two settings of the same four parameters. General in form: the medieval sketches' market rules are one setting of the second and third.
51. Change of regime during a run. Between 1069 and 1094 the same state switched the service draft to a tax and back, started and stopped lending, and in 1104 removed the canal's relay. In the other three sketches a ruleset's rules hold for the whole period. Here the rules that most affect a household are choices a government made and reversed, with the same people living under both. This sketch treats each as a setting of the scenario. The mechanism set has to decide whether such a setting can also change during a run, as an event or as a player's decision.
52. Examination. A competition on a fixed cycle with a quota of passes, open to a status, which moves the winner's household to a new status and class. Schooling is a want that raises a household's chance. Parameters: the cycle, the quotas by region, who may sit, the cost of preparing. Specific to this ruleset among the four.
53. Pay in several goods. A wage or salary made up of money, grain and cloth, valued by the payer, of which the receiver sells what the household does not use, and which the payer may pay short. Probably a parameter of terms of hire.
54. Work with a hazard. A dyke, a canal or a polder with a yearly upkeep in labour and materials charged to an actor and drawn from named rural units, whose neglect or failure floods land, takes it out of use for years or permanently, and displaces its people. General in form; the other sketches' works decay without consequence beyond the work.
55. Refugees. Whole households leaving a rural unit struck by flood or drought for the nearest place giving relief, and then returning, settling as guest households or being enlisted. Parameters: the threshold, the destination rule, the shares of each outcome. The other sketches' migration is of individuals drawn by wages. Probably general.
56. Limit on children. A cap on the children a poor household raises, by region. A parameter of demography.
57. Keeping an animal for an actor. A household keeps a horse for the state in return for the remission of a levy and makes good its loss. Specific, and perhaps a form of 47.

What the ruleset does without is as informative. It has no lord between the state and the household, no tithe, no town that governs itself or bargains for its rights, no guild that controls its trade, no rule on where grain is sold, and no military duty attached to land. Of the numbered mechanisms above, 2, 7, 15, 22, 23, 26, 36 and 41 are unused, and 14 and 17 are used with their main powers switched off.

## Sources

Primary texts are cited by title and chapter (juan). They were read in the transcriptions of Chinese Wikisource, which are not critical editions, and the quotations are this sketch's translations. A work marked "at second hand" was not read for this sketch: its figures come through a summary, a review, an abstract or another work's quotation.

Primary:

- Bi Zhongyan. Zhongshu beidui, 1080. Lost; quoted in Wenxian tongkao.
- Dou Yi and others. Song xingtong, 963. At second hand.
- Fan Zhongyan. Da shouzhao tiaochen shishi (the ten-point memorial), 1043.
- Li Jie. Yingzao fashi, 1103.
- Li Linfu and others. Tang liudian, 738.
- Li Tao. Xu Zizhi tongjian changbian, 1183. Cited as Changbian.
- Ma Duanlin. Wenxian tongkao, c. 1307.
- Meng Yuanlao. Dongjing meng Hua lu, preface dated 1147.
- Pang Yuanying. Wenchang zalu, 1080s.
- Shen Kuo. Mengxi bitan, c. 1088.
- Song huiyao jigao, compiled from Song documents and recovered in the nineteenth century. At second hand.
- Song Minqiu. Chunming tuichao lu, 1070s.
- Su Shi. Memorial on relief in Liangzhe, 1090; letter to Zhu Shouchang, c. 1082.
- Su Xun. Tian zhi, 1050s.
- Tuotuo and others. Song shi, 1345.
- Wang Pu. Wudai huiyao, 961. From memory.
- Zeng Gong. Yuezhou Zhao gong jiuzai ji, 1070s.
- Zhang Zeduan. Qingming shanghe tu (the Qingming scroll), early twelfth century. Palace Museum, Beijing.
- Zhu Yu. Pingzhou ketan, 1119. From memory.
- Zhuang Chuo. Jile bian, 1133.

Modern:

- Buck, John Lossing. Land Utilization in China. Chicago: University of Chicago Press, 1937. From memory.
- Chaffee, John W. The Thorny Gates of Learning in Sung China: A Social History of Examinations. Cambridge: Cambridge University Press, 1985. At second hand.
- Cheng Minsheng. Songdai wujia yanjiu. Beijing: Renmin chubanshe, 2008. At second hand.
- Ebrey, Patricia Buckley. The Inner Quarters: Marriage and the Lives of Chinese Women in the Sung Period. Berkeley: University of California Press, 1993. At second hand.
- Hansen, Valerie. "The Mystery of the Qingming Scroll and Its Subject: The Case Against Kaifeng." Journal of Song-Yuan Studies 26 (1996): 183–200.
- Hartwell, Robert. "A Cycle of Economic Change in Imperial China: Coal and Iron in Northeast China, 750–1350." Journal of the Economic and Social History of the Orient 10, no. 1 (1967): 102–159.
- Heng Chye Kiang. Cities of Aristocrats and Bureaucrats: The Development of Medieval Chinese Cityscapes. Honolulu: University of Hawai'i Press, 1999.
- Ho Ping-ti. "Early-Ripening Rice in Chinese History." Economic History Review 9, no. 2 (1956): 200–218.
- Kubota Kazuo. Sōdai Kaifū no kenkyū. Tokyo: Kyūko Shoin, 2007. At second hand.
- Li Bozhong. "'Xuanjing', 'jicui' yu 'Songdai Jiangnan nongye geming'." First published in Zhongguo shehui kexue in 2000; reported to this sketch from a reprint of 2001, with the bibliographic details from memory.
- Liang Gengyao. "Songdai Taihu pingyuan nongye shengchan wenti de zai jiantao." Taida wenshizhe xuebao 54 (2001). Abstract only.
- Peng Xinwei. A Monetary History of China. Translated by Edward H. Kaplan. 2 vols. Bellingham: Western Washington University, 1994. At second hand.
- Scogin, Hugh. "Poor Relief in Northern Sung China." Oriens Extremus 25, no. 1 (1978): 30–46.
- Shiba Yoshinobu. Commerce and Society in Sung China. Translated by Mark Elvin. Ann Arbor: Center for Chinese Studies, University of Michigan, 1970.
- Smith, Paul J. Taxing Heaven's Storehouse: Horses, Bureaucrats, and the Destruction of the Sichuan Tea Industry, 1074–1224. Cambridge, MA: Council on East Asian Studies, Harvard University, 1991.
- Smith, Paul Jakov. "Shen-tsung's Reign and the New Policies of Wang An-shih, 1067–1085." In The Cambridge History of China, vol. 5, part 1, The Sung Dynasty and Its Precursors, 907–1279, edited by Denis Twitchett and Paul Jakov Smith, 347–483. Cambridge: Cambridge University Press, 2009.
- Twitchett, Denis. "The T'ang Market System." Asia Major, new series 12, no. 2 (1966): 202–248.
- Wu Gou. Online essay on housing and rents in the Song capital, which quotes the Song huiyao's figures for the state's letting office. Used only for those figures.
- Zhang, Ling. The River, the Plain, and the State: An Environmental Drama in Northern Song China, 1048–1128. Cambridge: Cambridge University Press, 2016.
