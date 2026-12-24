# Building types: France and Rome

This document lists, for the High Medieval France and Imperial Rome rulesets, every building type each will declare and every other kind of work a tileset draws, with its identifier. Tilesets key their rules on these identifiers, which the rulesets declare when they are written as data in `rulesets/high-medieval-france/` and `rulesets/imperial-rome/`. The identifiers are fixed. What each type declares, such as its storeys, materials, dwelling shares, kinds of establishment, stores, cost and condition, is provisional until then.

The types follow [M55](../specs/mechanisms.md#m55-work): a ruleset declares a separate type only where the simulation treats the buildings differently. Kinds of establishment, such as a bakery, a tavern or a workshop, are not building types. They are declared in work ([M30](../specs/mechanisms.md#m30-occupation-and-posts)) and housed in any type that lists them. A region's manner of building is the tileset's to draw, a building's materials are its own within what its type allows, and a building known by name is a building of a general type with its name in the gazetteer. An identifier used in both rulesets means the same thing in both.

Each ruleset's types and works are divided into those its reference town needs, which a tileset for an ordinary town draws, and the rest, which such a tileset may leave to its fallback. France's reference town is the market town of [its sketch](high-medieval-france.md), taken with a royal prévôté rather than a castle. Rome's is Pompeii, from [its sketch](imperial-rome.md).

## High Medieval France

### Building types the reference town needs

- `house`: the town house of an artisan, trader or notable, one to four storeys, with a shop or workshop on the street; it may be divided into floors and rooms, and it houses the establishments of the crafts, trades and taverns.
- `small-house`: a whole small house, the dwelling of a master of a common craft; it houses the workshops of the crafts common in a market town; the sketch gives it a rent and a class of its own, and it is let whole.
- `great-house`: a great house round a courtyard (hôtel) of a noble, prelate or patrician; it is held whole, by the great class, with its servants, stables and stores.
- `lodging-house`: a house letting beds by the night, by the gates, bridges and hospitals; it is the type divided into beds, the dwelling of the destitute and of travellers.
- `cottage`: a one-storey dwelling with a yard or garden, of a labourer or smallholder on the town's edge or in a village; it is let whole, houses no shop, and is thatched by default.
- `farmhouse`: a substantial peasant's house with its yard; it houses a farm and its servants, and stores the farm's grain, animals and tools.
- `barn`: a store of unthreshed sheaves, on a farm or as a tithe-holder's tithe barn; it is a store with no dwelling.
- `granary`: a store of threshed grain in town, held by a church, a lord or a merchant; its losses and its rule of release differ from a barn's.
- `bakehouse`: the lord's oven, which bound households must use for a share of their bread; it is a monopoly facility, unlike a baker's oven, which is an establishment in a house.
- `mill`: the lord's mill, on a river or under a bridge; it is a monopoly facility that grinds for a share of the grain.
- `market-hall`: the covered hall of a market, where grain, bread and meat are sold, and a city's halls for one good, such as a meat market; it houses a market rather than establishments.
- `parish-church`: the church of a parish; it houses the parish and its priest, and is the church its households are assigned to.
- `religious-house`: a church with a cloister and lodgings for a community of monks, canons or friars, from a town's priory or collegiate church to a great abbey; it houses an institutional household.
- `hospital`: a house for the sick poor and travellers, or for lepers outside the walls; it houses an institutional household whose members arrive sick.
- `town-hall`: the seat of a town government or a lord's officer, such as a commune's hall or a prévôté; it houses offices and their court.
- `cemetery`: a churchyard or a town's burial ground; it is a source of contamination that fouls the wells near it.

### Other building types

- `press-house`: the lord's wine press, which bound wine-growers must use for a share of their wine; it is a monopoly facility of wine country.
- `cathedral`: a bishop's church with its chapter and close; it houses the bishop's seat and the chapter, and makes its town a cité.
- `college`: a university college with a fixed number of places and an endowment; it houses an institutional household in a university town.
- `castle`: the fortified seat of a lord or prince, with a garrison under a castellan; it houses the garrison as an institutional household. The Louvre and the Châtelet are castles named in the gazetteer.
- `palace`: the residence of a ruling prince, such as the palace on the Île de la Cité; it houses the prince's family and the court.

### Kinds of work the reference town needs

- `town-wall`: a fortification along a line; it encloses the town, setting what lies inside and outside, and its upkeep is the largest charge on a walled town.
- `tower`: a fortification at a point, on or beside the wall.
- `gate`: a fortification placed in the wall, where a street passes through it; it is a gateway with a capacity and a toll.
- `bridge`: a work on a street segment over water, with a capacity and a toll, held by a lord or the town; a flood that destroys it closes the route. A footbridge is a bridge on a footpath.
- `well`: a water feature at a point, a well in a private courtyard, kept by the holder of the lot; it is a source of water that a nearby cesspit can foul.
- `public-well`: a water feature at a point, a well at a street corner, kept by the commune, or by the lord where there is none; it is a source of water like any other well.
- `market-place`: the open ground where the market is held; it is public ground, on which building is fined or licensed.

### Other kinds of work

- `paving`: paving on a street segment, on the main streets and market places of larger towns; it lowers travel time and contamination, and has an upkeep.
- `fountain`: a water feature at a point, a public outlet of piped spring water, as on the right bank at Paris.
- `aqueduct`: a channel bringing spring water to fountains, as from Belleville to Paris.
- `quay`: a landing on a river where goods arrive from outside, such as the Grève at Paris; it is a gateway.

## Imperial Rome

### Building types the reference town needs

- `domus`: the house of one household and its slaves, round an atrium, courtyard or peristyle; it is held whole by a notable or rich trader, often with shops let along its front, and may house the shop, workshop or office of its owner's business.
- `house`: the ordinary house of a shopkeeper's or craftsman's household, with the shop or workshop on the street and the living rooms behind or above, such as the strip house of Gaul and Britain; it houses the establishments of the shops and trades.
- `insula`: a block of shops with apartments above, from a flat over shops of two storeys to a block of six; it is divided into floors and rooms, dearer below and cheaper above.
- `lodging-house`: a house or inn letting beds by the night or the week, near the gates and on the roads into the town.
- `market-hall`: a market building round a court, such as the macellum on Pompeii's forum; it houses a market rather than establishments.
- `temple`: a temple of a cult, with its priests; a standing may rest on its condition, and it is often a benefaction.
- `basilica`: the public hall on the forum for courts and business; it houses the magistrates' courts.
- `town-hall`: the council house of the decurions and the offices of the magistrates.
- `guild-hall`: the meeting hall of a collegium or of the Augustales; it houses a body.
- `baths`: public baths fed by the aqueduct; they provide bathing as a flow good and draw water in priority to private grants.
- `palaestra`: an exercise court with porticoes, often beside the baths, or the gymnasium of an eastern city; an office may be charged with its upkeep.
- `theatre`: a theatre or covered theatre, built by magistrates and benefactors for plays and shows.
- `amphitheatre`: an arena for games, built by magistrates and benefactors, and the scene of riots between towns.
- `portico`: a free-standing colonnade or colonnaded enclosure, round a forum or a temple, or a public hall such as the Porticus Minucia, where the dole was given.
- `shrine`: a crossroads shrine of a neighbourhood, kept by its magistri, or the shrine of a village.
- `tomb`: a tomb by the roads outside the gates, where burial inside the town is barred.
- `latrine`: a public latrine; it is a source of contamination and of the urine that fullers bought, which a levy may tax.

### Other building types

- `farmhouse`: the house of a smallholder or tenant with its yard, stores and pens, in the territory and its villages; it houses a farm and stores its stock.
- `villa`: a rich family's country house and estate, worked by slaves under an overseer; it houses the estate and its stores and presses.
- `warehouse`: a range of storerooms round a court (horrea), owned by the state, rich families or investors and let in parts; it holds a city's stocks and the dole's grain.
- `road-station`: a station of the state post on a road (mansio), often in a village; it lodges those travelling on state business.
- `barracks`: the barracks or outpost of a unit without walls, such as a cohort of the vigiles; it houses an institutional household.
- `fort`: a legionary fortress, an auxiliary fort or a city's camp, such as the praetorian camp at Rome; it houses a garrison and draws a civilian settlement beside it.
- `palace`: the residence of the ruler, such as the palace on the Palatine, or of a governor; it houses the ruler's or governor's family and the court or staff.

### Kinds of work the reference town needs

- `town-wall`: a fortification along a line; in the interior of the empire it has no upkeep and is often built against.
- `tower`: a fortification at a point, on or beside the wall.
- `gate`: a fortification placed in the wall, where a street passes through it; it is a gateway with a capacity and a toll.
- `well`: a water feature at a point, a deep well on a private lot, kept by the holder of the lot.
- `public-well`: a water feature at a point, a deep well in a street, kept by the town.
- `fountain`: a water feature at a point, a street fountain fed by the aqueduct, about one to every 200 to 300 people.
- `water-tower`: a water feature at a point, a pier with a tank that lowers the pressure between the distribution tank and the fountains.
- `distribution-tank`: a water feature at a point (castellum aquae), where the aqueduct's water is divided among the town's pipes.
- `paving`: paving on a street segment, with raised footways and stepping stones; it lowers travel time and contamination, and the owners along it keep it.
- `market-place`: the open ground where the market is held, such as a forum; it is public ground, which owners encroach on and the town reclaims.

### Other kinds of work

- `aqueduct`: a channel bringing water from springs to a town's distribution tanks, carried on arches or underground.
- `imperial-aqueduct`: an aqueduct at Rome, larger than a town's and kept by the emperor's fund and the water commissioner's gangs.
- `imperial-tower`: a wall tower at Rome, kept by the emperor's fund.
- `imperial-gate`: a gate at Rome, kept by the emperor's fund.
- `imperial-tank`: a distribution tank at Rome, kept by the emperor's fund; Rome had 247 of them.
- `street-basin`: a water feature at a point, a public basin at Rome fed by the aqueducts and kept by the emperor's fund, about one to every 1,500 people.
- `sewer`: a covered sewer under a street segment, such as Rome's; it lowers contamination.
- `imperial-sewer`: a covered sewer at Rome, kept by the emperor's fund.
- `bridge`: a work on a street segment over water, with a capacity and a toll.
- `imperial-bridge`: a bridge at Rome, kept by the emperor's fund; it has a capacity and no toll.
- `quay`: a landing on a river or harbour where goods arrive from outside; it is a gateway.
- `imperial-quay`: a landing on the river at Rome, kept by the emperor's fund; it is a gateway.
- `harbour`: a water feature over an area, a harbour basin with its moles, such as Portus; it is a gateway with a seasonal capacity.
- `imperial-harbour`: the harbour basin that serves Rome, kept by the emperor's fund; it is a gateway with a seasonal capacity.
