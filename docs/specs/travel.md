# Travel

Distance costs hours, and travel says how many ([Design](../Design.md), "Travel"). This document specifies how long it takes to go from one place in the city to another, how the simulation knows it without searching for a path for each household or shipment, which facility each household uses, how crowding slows the streets, and what happens when the streets change during a run. It covers the city plane. A route leg outside it has a transit time of its own ([M22](mechanisms.md#m22-route-leg)).

There are two ways to get a distance. The travel tables give an estimate for any two places in the city, for trips to work and to markets and for carriage. The exact search finds the nearest facilities of a kind for every home at once, for wells and the other facilities that people visit close to home.

## Level distance

Travel is measured in level distance. The level distance of a street is the length of flat, unpaved, uncrowded street that takes as long to go along. A steep street of 100 m may have a level distance of 150 m. The time of a trip is its level distance divided by the speed of whoever makes it. So one table serves every speed, and a change to a ruleset's speeds changes no table.

The level distance between two places is the same in both directions, since the regular trips go out and come back, and [slope](#slope) is averaged over the two.

For a segment and within a search it is in whole decimetres, in 32 bits, and a way whose sum does not fit is no way. What is kept is in whole metres, in 16 bits, rounded once from decimetres to the nearest with halves up. There 65,535 means that there is no way, and a distance over 65,534 m is held as 65,534.

### From distance to time

Time is worked out when it is read, and rounded once, to the nearest unit with halves up. The two legs of a trip out and back are added before rounding.

- A walker goes at the ruleset's `walking_speed`, in metres an hour ([ruleset](ruleset.md#carriage)). At `v` metres an hour, `d` metres take `floor((120·d + v) / (2·v))` minutes.
- A mode of carriage has a speed in kilometres a day. Its day is the day's working minutes ([ruleset](ruleset.md#working-time)). At `k` kilometres a day, on a day of `w` working minutes, `d` metres take `floor((2·d·w + 1000·k) / (2000·k))` minutes. A cart therefore covers the same distance on a short winter day as on a long summer one, as the ruleset states its speed.

## Networks

A network is the part of the street graph that a kind of traveller can use. Its nodes are the street nodes that its segments join. There are up to three:

- the foot network, every open segment whose kind of leg is not on water;
- the cart network, where the city has one ([Carts](#carts)), in the parts that count;
- the water network, every open segment whose kind of leg is on water, where the city has any, in the parts that count.

The parts of the cart network and of the water network that count are those that contain a gateway's node or, if none does, the one with the most nodes, the first by identifier among equals. The others are left out of the network, so that they take none of its zones.

Each has its own zones and tables. A segment is open unless it is planned and not yet built, its kind of leg is out of season, or a work on it has failed that closes it ([ruleset](ruleset.md#effects)). The document has no field yet that marks a segment as planned, so until it has one no segment is. A segment's kind of leg is its own, or the one given by the first of its works, in the order of the identifiers of their kinds, that gives one and has not failed. Segments are taken in identifier order, and one that would be the 256th at either of its nodes is left out of the network.

A mode of carriage uses the water network for its kinds of leg on water, and for those on land the foot network or the cart network, as [Carts](#carts) says. A ban on a mode in a jurisdiction or at some hours (`forbidden`, [ruleset](ruleset.md#carriage)) is not in the tables, which would otherwise need a copy for each ban. Whoever allots carriage applies it.

### Carts

A mode that has no `capital`, such as a porter, goes where walkers go. Inside the city it uses the foot network, whatever land kinds its `legs` name. They matter to it only on route legs.

A mode that has capital, such as a cart or a pack animal, can be kept out of footpaths and lanes of stairs. A city has a cart network if some mode with capital that goes by land cannot use the kind of one of the city's open land segments. So a rebuild after a segment opens or closes can add a cart network or take it away. The cart network is the open land segments whose kinds every such mode can use, and it serves all of them. So where a cart can use roads and a pack horse roads and footpaths, both are kept to roads inside the city. In a city without a cart network they use the foot network.

If there is no kind that all of them can use, the cart network is empty. They then have no way in the city, and a finding reports it.

The cart end of a node is the node of the cart network with the least level distance from it on foot, and of those equally near, the first in identifier order. A place that a cart cannot reach has the cart ends of the nodes at both ends of its segment or, if it is at a node, of that node and of those that one segment joins it to. A trip uses the cart ends, one for each such place, that give it the least level distance in all, and of equal ones the first in identifier order, those of the origin before those of the destination. The way between a place and its cart end is added at the cart's speed, and its length to the length of the trip. There is no way only if none of the cart ends gives one. The cart end of every node of the foot network comes from one search, made with the tables, outward from the nodes of the cart network. So a short road that joins no other is nobody's cart end, and a place on it has its cart ends elsewhere.

Between two places on the same segment a cart goes along it, whether or not that segment is in the cart network. If a cart cannot reach one of two places, and one segment joins them because either or both are at a node, it goes along that segment where that is shorter than by the cart ends. Two places at the same node are no distance apart. None of this holds if the cart network is empty.

### Water

The nodes where a segment on water meets one on land are landings, and so is a gateway's node on the water network. Goods that go by boat are carried from their origin to a landing, by boat to another, and from there to where they are going. Each place uses the landing nearest to it on the land network that serves the mode that carries there, and of those equally near the first in identifier order, found by one search on each of those networks outward from the landings on it, made with the tables. So a landing that only a stair leads to serves porters and not carts. A place that a cart cannot reach uses the landing with the least level distance by any of its cart ends, and has none if there is no way from any of them. A place at a landing uses that landing, whatever carries there. Water that is left out of the network has no landings. If two places use the same landing, there is no way between them by boat.

Water inside the plane is still water for travel. A street segment has no direction of current, so a mode's `upstream` and `downstream` speeds apply only to route legs. Slope and crowding do not apply on water.

## Places

A place is a position along a street segment, as an entrance is, with the point of the street there. The simulation stores places, and never a zone's number, since zones are numbered afresh at each rebuild.

- A building's place is the first of its entrances, and a dwelling, an establishment or a store in the building has the same.
- A parcel's place, and that of a building without entrances, is the middle of the first span of the parcel's frontage.
- With neither, the place is the nearest point of the nearest segment, as [`along`](queries.md#where-a-point-lies-along-a-street) finds it from the centroid of the footprint or parcel. The straight line to it is added to every trip, and to its length.
- A water feature's place, such as a well's, is the nearest point of the nearest segment, with the straight line to it.
- A gateway's place is its street node.

An entrance or a span on a segment outside the foot network is passed over. A place on a segment divides the segment's level distance in proportion to its offset, rounded to the nearest decimetre.

## The level distance of a segment

A segment's level distance is its measured length ([queries](queries.md#measuring-along-a-line)) multiplied by three factors in thousandths: slope, works and crowding. For a length of `l` decimetres and factors `s`, `w` and `c` it is `floor((2·l·s·w·c + 10⁹) / (2·10⁹))`, worked out in 128 bits, and at least 1. This is the only rounding of the three. Nothing else changes it. Width matters only through crowding, and a street's rank does not matter.

### Slope

The factor comes from Tobler's hiking function, which gives a walker's speed on a footpath of slope `S`, the rise over the length, as `6·exp(−3.5·|S + 0.05|)` km/h, or 5 km/h on the level ([W. Tobler, "Three Presentations on Geographical Analysis and Modeling"](https://escholarship.org/content/qt05r820mz/qt05r820mz.pdf), NCGIA Technical Report 93-1, 1993, figure II, fitted to measurements by E. Imhof, 1950). Only its ratios are used, since the speed on the level is the ruleset's. The factor is the time up and the time down, averaged, over the time on the level. In thousandths it is 1000 on the level, 1015 at a slope of 5%, 1210 at 10%, 1441 at 15%, 1716 at 20%, 2045 at 25%, 2436 at 30%, 3456 at 40% and 4905 at 50%. Between these it is interpolated in a straight line, rounded to the nearest with halves up, and beyond 50% it stays at 4905. Tobler gives no range of slopes for which the function holds, so the limit is an assumption.

The same factor serves carts, which is an assumption, since no measurements of a cart's speed on a slope have been found. A loaded cart feels a slope more than a walker does. Of the load that a horse can draw on the level, it can draw 0.64 up a slope of 1 in 30, 0.40 up 1 in 20 and 0.25 up 1 in 10, though this varies greatly with the road ([W. M. Gillespie, _A Manual of the Principles and Practice of Road-Making_](https://archive.org/details/manualofprincipl00gillrich), 3rd edition, p. 34). But that is load and not speed, and carters met a slope with a smaller load or an extra animal. And where carts use the foot network they read the same table, so a factor of their own would make a cart's time depend on whether the city has a stair somewhere. The tables therefore make steep streets easier for carts than they were.

A segment is divided into equal stretches, as many as its length over 20 m, rounded to the nearest, but at least one and at most 10,000. So only a segment of over 200 km has longer stretches, and no line that an edit or a document gives takes long to measure. Each stretch has the slope of the rise between its ends over its measured length, with the heights of the cells of the [height grid](terrain.md#the-grid) that hold them, or of the nearest cells for ends on the north or east edge of the plane. The cells are 4 m wide, so the rise over a much shorter stretch would say more about the grid than about the ground. A segment with a work that closes it once failed, such as a bridge, is one stretch, because the ground under it is not what people walk on. The segment's factor is the average of its stretches' factors, rounded to the nearest with halves up.

### Works

The factor for works is the product of the `time` of each work on the segment that has a [route effect](ruleset.md#effects), as its condition scales it, taken in the order of the identifiers of their kinds. Each is rounded to the nearest thousandth with halves up once scaled, and so is the product after each. It is 1000 without one, from 1 to 1,000,000, and less than 1000 on a paved street that is quicker than a muddy one.

A work's condition changes a little at a time, so its factor is not followed from day to day. It is read [once a quarter](#the-calendar), and stays as it was unless it differs from the factor in force by at least an eighth of it.

### Crowding

The factor for crowding is that of the segment's [band](#bands). It comes from Weidmann's curve for walkers on the level, all going one way, who at a density of `D` people a square metre walk at `1.34·(1 − exp(−1.913·(1/D − 1/5.4)))` m/s ([U. Weidmann, _Transporttechnik der Fussgänger_](https://www.asim.uni-wuppertal.de/fileadmin/bauing/asim/Datenbank/Data_from_literature/Fundamental_Diagrams/weidmann-1993_01.pdf), ETH Zürich, IVT 90, 2nd edition, 1993, eq. 18). The flow for each metre of width is the density times the speed. It is greatest, at 73.5 people a minute, at 1.75 people a square metre and 0.70 m/s (p. 63). The factor is 1.34 m/s over the speed at the middle of the band's flows, taking the lower of the two densities that give a flow, so only the ratio of Weidmann's speeds is used:

- up to 45 people a minute, where walking slows by less than 6%: 1000;
- over 45 and up to 60: 1115;
- over 60 and up to 73.5: 1347;
- over 73.5, which is more than a street can pass: 1914, from the speed at the greatest flow.

Where the bands divide is a choice. In a street people walk both ways, and are taken to be slowed as much as by the same flow in one direction.

## Zones

The nodes of a network are grouped into zones, at most 500 in the foot network and 250 in each of the others. A zone is a connected set of nodes that lie near each other.

A network with no more nodes than that has a zone for each node. Its tables are then exact, so a village or a small town has no error from zones. In a larger one:

- The [plane](terrain.md#the-plane) and the ground beyond it are divided into square cells, counted from the south-west corner of the city's bounds, below zero to the west and the south of it. A node on the north or east edge of the bounds is in the last cell inside them. The cells go as far as the streets do, beyond the plane too. The nodes in a cell that are joined by segments between nodes of the same cell are a piece.
- A segment with a [levy point](#levy-points) does not join the nodes at its ends, and a gate's node with one is a piece by itself. So a zone never lies on both sides of a toll.
- A piece is small if the segments within it have a total measured length of less than a quarter of a cell's side. A small piece is joined to the piece at the other end of the shortest segment that leads from it to a piece that is not small, and among equals of the first by identifier. Segments and nodes with levy points are passed over. A small piece with no such segment is a zone as it is. Small pieces are never joined to each other, which would make long chains of them.
- Zones are numbered in the order of the first identifier among their nodes.

The zones are therefore a function of the network and the size of the cells alone. They do not depend on crowding, and an edit to the streets changes only the zones near it, though their numbers may change.

The size of the cells is chosen when a run starts, or when the network appears during one, and kept while the city has the network. The first size tried is 8 m, and each one after it is a thirty-second part larger than the last, rounded up to a whole metre, until there are few enough zones. The last is 3,355,444 m, which spans every place within the coordinate limit, and then the whole city is one cell. A city may be small, or empty, when its bounds are fixed, so the sizes go on past them and past the plane. While nothing is built beyond the bounds, every size from their longer side up gives the same zones. If that still leaves too many, the sizes are tried again from the first with levy points no longer dividing zones. A levy can then be missed or charged wrongly at the ends of a trip, and a finding reports it. When the tables are next made, the same size is tried with levy points dividing zones, and kept in that way if it gives no more zones than the network may have. If a network is in more separate parts than it may have zones, only those with the most nodes have zones, the first by identifier among equals, and the others cannot be reached, whether the size of the cells is newly chosen or kept.

The size is chosen again only when edits have made a tenth more zones than the limit, 550 or 275. A network with a zone for each node keeps them until it has that many nodes. So a small edit does not move every zone.

Parts of a network that are not joined to each other never share a zone, and no way between them is given. [Validation](validation.md) reports a city whose gates, gateways and entrances are not all in one part.

The number of zones does not grow with the city. At the supported maximum the city is as wide as at the ceiling, so a zone covers about as much ground, with more nodes in it.

A zone's centre is its node nearest to the average position of its nodes in a straight line, and among equals the first by identifier. Two zones touch if a segment joins a node of one to a node of the other, or if both are joined in this way to the same gate's node.

### The zone of a place

A place belongs to the zone of the nearer end of its segment, by level distance, and at an equal distance to that of the segment's `from` node. A place on a segment that divides zones, because it has a tolled work or leads to a tolled gate's node, belongs to the zones of both ends, and [each trip](#reading-a-trip) leaves it by one of them. A gateway belongs to the zone of its node.

## The tables

For each network, with `Z` zones and `N` nodes, the tables are:

- the distance table: the level distance in metres from every zone's centre to every other's, 16 bits each, `Z × Z`;
- the next-step table: for every zone, the next segment on the way to its centre from every node, 8 bits each, `Z × N`;
- the length table: the measured length in metres of the way that the next steps give between each two centres, 16 bits each, `Z × Z`;
- the tariff table, only where the network has a kind of leg with a `tariff` multiple: the same length with each segment multiplied by its kind's multiple, 32 bits each, `Z × Z`;
- the levy table: which [levy points](#levy-points) are passed on that way, 32 bits each, `Z × Z`;
- the end table: 16 [corrections](#the-ends-of-a-trip) for every node, 16 bits each and signed, `16 × N`;
- the near table: the level distance in metres from every node to its own zone's centre and to those of the zones that touch it, 16 bits each;
- the detour table: for every zone and each of eight lines, the three sums of a [detour](#near-trips), 64 bits each, `24 × Z`.

The tables are laid out by the zone that is travelled to, so that a route reads one row.

A next step is a segment's position among those of the network at the node, in identifier order. It is 255 at the centre itself and where there is no way.

Every value follows from the level distances of the segments, and not from how the search is made:

- The distance from a node to a centre is the least sum of level distances over the ways between them.
- The next step from a node is the first segment, in identifier order, that starts a way of that least sum. Every segment has a level distance of at least 1 dm, so following next steps always arrives.
- The lengths, tariffs and levy points are those of the way that the next steps give.

One search outward from each centre gives all of them. The searches are independent of one another.

### Levy points

Goods owe some levies for passing a point, as at a bridge or a gate ([M42](mechanisms.md#m42-levy)). A levy point is one of:

- a gate of the kind of work that such a levy names, at every node where a street passes through it, such as one at each face of the wall;
- a segment with a work of that kind;
- all the segments of a kind of leg on which a levy falls, which together are one point, and do not divide zones.

Every levy on passage that the ruleset declares makes points, whatever its switch and jurisdiction, so a switch changes no table. Whether goods owe the levy is worked out when they pass. A segment with two works of such kinds has two points, whose payees may differ.

Goods pass a gate when their way goes through a node of it, and a segment with a levy point when they go its whole length.

The levy table holds the number of a list of the points on the way, in order, including those at its first and last nodes. The list from a gate's node to itself is the gate alone, and that from any other centre to itself is empty. Each point is in a list once, where it is first passed. Ways with the same points share a list. The points of a trip are those on the way between the two centres of the zones that the [estimate](#reading-a-trip) uses or, in a network with a zone for each node, between the two ends chosen. The table is in whole metres, so in such a network the least sum may go to an end less than a metre away and back past the place. The first step from that end then leads along the place's own segment, and the points are those on the way from the other end. A trip along one segment has none. The point of a segment that either place is on is left out, since the goods go only part of the way along it, unless it is the point of a kind of leg.

Goods from a house just inside a gate to a market inside therefore pay nothing. Those from there to a house just outside it pay once, and so do those that arrive at a gateway whose node is a gate's. But goods that go through a gate's node between two streets on the same side of the wall also pay, because the table does not know the sides of a gate. A street that runs along a wall should therefore meet the street through the gate at a node of its own.

The searches that give cart ends and landings also give each node the number of a list, of the points on its way there. A trip by cart has the points of the way to a cart end, of the way between the two cart ends and of the way from the other, and a trip by boat those of its three parts in the same way. They are those of the ways that the distance is measured by, whichever of equal ways that is, but never one that goes back past the place. A trip has each levy point once, of whatever kind, over all its parts, and on a trip by boat a point belongs to the first part that passes it. The points of the last part are in the order of the way from the destination, reversed, so one that is passed twice there is where it is last passed. A cart that goes along one segment to or from a gate's node passes the gate.

In a network grouped into zones the points are those of the way between two centres. So a trip may have a point that its real way does not pass, or miss one that it does, where the best way from a place is not the best way from its zone's centre, as when each is near a different bridge.

A point's payee is kept with the point and read when the goods pass, so a change of payee changes no table. A change that adds, removes or moves a point is a [cause of a rebuild](#rebuilds).

## Reading a trip

The estimate for a trip between two places is the first of these that applies:

- On the same segment, the level distance between them along it.
- In a network with a zone for each node, the least sum, over the ends of the two segments, of the way from the first place to an end, the distance table, and the way from an end to the second place.
- In the same zone, or in two zones that touch, the [near rule](#near-trips).
- Otherwise the distance between the two centres, with the correction for each end added, and no less than the least distance.

A place that belongs to two zones may be left by either. Each pair of a zone of the one place and a zone of the other then has an estimate by the last two rules, and the trip goes by the pair with the least, and of equal pairs by the first, by the numbers of the zones. For zones that don't touch, a pair is left out if a place that belongs to two zones would be left by an end from which the first step toward the other centre leads back along the place's own segment, unless that leaves out every pair. An estimate by zones that touch has two more limits here:

- It is no less than the least way by the ends of the segments that are in those zones, or by either end for a place that belongs to one zone. That is the way from the place to the end, the least distance between the two nodes, and the way from there to the other place. If one of the nodes is a gate's that is a zone by itself, the near table has the distance between them.
- The upper limit of a [near trip](#near-trips) applies to the estimate, but not to the comparison of pairs. Of pairs that are equal then, one without a gate's zone comes first, since an estimate may be limited by the way through a gate where goods don't go through it. After that comes the least estimate as limited.

The distance, the length, the levy points and the route of the trip all use the same pair.

The least distance between two places is the straight line between them multiplied by the least factor for works in force in the network, or by 1000 thousandths if none is less. No way can be shorter, since slope and crowding only lengthen one, and a wholly paved way may be as short.

A trip is summed in decimetres, with the line added for a place that has one, and rounded to the nearest metre once, at the end, with halves up. The least distance is rounded down to a decimetre.

If the distance table says that there is no way, the answer is that there is none. It is never a large number.

### The ends of a trip

A place is rarely at its zone's centre. Someone who lives on the side of the zone nearer to their work has less far to go than from the centre, and someone on the other side has farther. So each node has 16 corrections, one for each of the 16 points of the compass, by the direction from its zone's centre to the other zone's.

- Two neighbouring points are taken for each direction. Say that it is `x` along the nearer axis and `y` across it, or east if both are 0. The points next to an axis are at a slope `y/x` of 0.414214, and the diagonals at 1. The direction lies between the two points on either side of its slope, and as far from each as its slope is in proportion. The nearest point is the closer by that measure, and the one nearer to the axis if both are as close.
- A correction is the average, over the zones whose centres are nearest to that point of the compass, of the distance from the node to the other centre less the distance from its own centre to it. It may be negative. Zones that the near rule covers and zones that cannot be reached are left out. The average is rounded to the nearest metre with halves up. If no zone is left, the node has no correction for that point.

A trip's correction at an end is the least, over the ends of the place's segment that are in its zone, of the way from the place to that end and that node's correction in the direction of the other zone. That correction is blended from those of the direction's two points, in proportion to how near it is to each, and rounded to the nearest decimetre with halves up. If there is none for one of the points, the other's is used alone. The nearer point always has one, since the other zone is itself among those that it averages.

### Near trips

The way through a centre may be longer than a short trip, so the estimate for one starts from the straight line between the places, multiplied by the detour of the two zones in its direction. A way along a line of streets has less of a detour than one across them. So there is a detour for each of the eight lines through opposite points of the compass. It is the sum of the level distances from the nodes of both zones to the centres in the near table, over the sum of the straight lines, of those whose straight line is nearest to that line of the compass. If the straight lines sum to 0, the ways of both zones along all eight lines are used instead. If those sum to 0 too, it is the detour of the whole network along the line, or 1 if there is none. The straight line between the places is multiplied by the detours of the two lines that its direction lies between, each product is rounded to the nearest decimetre with halves up, and the two are blended as corrections are.

The near table gives limits to that. The distance of a place from a centre is the least, over the ends of its segment that have the centre in the near table, of the way to that end and the distance from there. For each centre that both places have, at distances `a` and `b`, the trip is at most `a + b`. If both ends of both segments have it, the trip is also at least `|a − b|`. The estimate is raised to the largest of the lower limits and to the least distance, and then lowered to the smallest of the upper ones. So for two houses that face each other across a river, in zones that only a distant bridge joins, the estimate includes the way over the bridge. Two houses on either side of a gate are no farther apart than the way through its node.

### Real length

Level distance says how long a trip takes. What is charged or lost by distance uses real length instead:

- the tariff of a mode for each tonne-kilometre ([M21](mechanisms.md#m21-carriage-mode)), which uses the tariff table where a kind of leg has a multiple ([M22](mechanisms.md#m22-route-leg));
- the loss of cargo for each hundred kilometres, and the number of relay stations passed ([M21](mechanisms.md#m21-carriage-mode));
- the distance to which a payer must carry what is owed ([M7](mechanisms.md#m7-obligation)) or a consignment ([M24](mechanisms.md#m24-consignment));
- the distance to the fields within which day labourers take harvest work ([M32](mechanisms.md#m32-labour-budget)).

The length of a trip follows from its estimate `e`, in decimetres and without the lines added at its ends. Those are then added to the length, and it is rounded to metres as the estimate is:

- On the same segment, it is the measured length between the places.
- In a network with a zone for each node, it is the measured length of the way chosen: the two parts of segments and the length table.
- For a near trip, it is `floor((2·e·L + D) / (2·D))`, where `D` is the straight line multiplied by the blended detour, before the limits are applied, and `L` is the same with the measured lengths of the ways in place of their level distances. If `D` is 0, the length is `e`.
- Otherwise it is the same with the length and the distance between the two centres for `L` and `D`, and is `e` if `D` is 0.

The length for a tariff is worked out in the same way with each segment's length multiplied by its kind's multiple. The searches that give cart ends and landings carry both lengths, so the last part of a way has its own.

### Following a route

A route is read by following next steps from the origin's segment to the centre of the destination's zone. It starts at the end of that segment that the estimate used, which for a near trip is the nearer of those in the zone that the place is left by. If that node is not in the destination's zone and the first step from it leads along the segment, the route starts at the other end. It ends at the first node in the destination's zone, or before the segment that the destination is on if it comes to that first. So the segments that the two places are on are never part of it. The zones it passes through are those of its nodes. Nothing stores routes. A walker who is drawn follows the next steps until the route enters the destination's zone, and the exact way from there, which the program that draws them finds.

## The exact search

Households use the tables for work and markets, and the exact search for the other facilities that they visit. The kinds of these are numbered from 0: first the outlets of each flow good, such as a well or a bath, in the order of the goods in the ruleset ([M10](mechanisms.md#m10-flow-good)), and then the places where each distribution is given out, in the order of the distributions ([M46](mechanisms.md#m46-distribution)).

### What is a facility

These give households a flow good:

- a building whose type lists the good among its `flows`, such as a bathhouse;
- an outlet that serves the good, if its class is `public` and it is `drawn` ([Water networks](ruleset.md#water-networks)). Those of the classes `institution` and `grant` serve those they were made for, and households do not fetch the good from one that is not `drawn`, such as a pipe into a bath;
- a well whose water is `drinkable`, for any flow good that some kind of outlet serves and that is measured rather than counted. The flow goods that wells give are water for drinking, so a brackish well gives none. A well gives the water that a fountain gives, and not a visit to a bath. A spring or a river reaches households only through an outlet.

A water feature that is a line stands at its last point, where water leaves it, and one that is an area at its middle.

A well whose work is kept by its `holder` serves only the households that live on the parcel where it stands. If it stands on no parcel, nobody holds it, and anyone may use it. Where parcels overlap, it stands on the first by identifier. A run neither starts nor is loaded in a city whose parcels overlap or crowd together so much that finding those of the wells takes more than 1,000,000,000 steps, each of which looks at a row or a cell of an index of the parcels, or compares a well with a box or an edge. That a holder's neighbours have no use of the well is an assumption. Such a well is not part of the search on the network. The nearest one on a home's own parcel may be one of the home's four, at the length of the straight line from the middle of its building. A facility on the network that is as near comes before it.

A building's capacity is the one that its type gives. Wells and outlets have no limit, as neither the city document nor the ruleset gives them one.

A household seeks a flow good if it is the one that it prefers for one of its needs ([Needs](needs.md)), and it seeks as much as fills the need for a day. A need that it has only on the days of a [mark](ruleset.md#marks) is not counted, since a facility is given out for a week and one feast should not set the places for all of it. A household without a home seeks none.

### The nearest few

The search goes outward on the foot network from all the facilities of a kind at once, and gives each node the four facilities nearest to it, with the exact level distance to each. A node is therefore reached at most four times, however many facilities there are. A home's four are the nearest of those of the two ends of its segment and any on the segment itself, which are also reached along it. A straight line from the street to the home or to the facility is part of the distance. Of two equally near, the first by identifier comes first.

Four is the limit that [the rules for claims](claims.md#giving-out-places) ask for, and it does not grow with the city, because a home in a larger city has no more facilities around it. It is an assumption, to be checked against how many homes the second search is left with.

The four of every node are kept, with their distances in decimetres. They depend only on the network and on the facilities, so a kind is searched for again only when one of these changes: every kind with a rebuild of the tables, as part of the same job, and one kind at the dawn after a facility of the kind opens or closes. The job finds the places of the facilities on the new network before it searches.

A distribution may have a `catchment`. A home farther from the facility than that, by level distance, does not have it among its four, and is never sent to it. The distances are compared in decimetres.

### Giving out the facilities

Once a week each kind that has a facility with a limit is given out to all the households that seek it, on the day whose remainder by 7 is that of the kind's number, at the start of the weekly work and before any household's hours are allotted. A kind without limits is not given out weekly, since what is nearest to a home changes only with the streets and the facilities. It is given out to every household that has a home, whether or not it seeks the good that day, because it may seek some on a later one, such as a feast. A kind is also given out at the dawn after a facility of the kind opens or closes, and every kind at the dawn of day 0 and of any [rebuild](#rebuilds) but the one for the quarter, before anything reads it. A kind that is given out at a dawn is not given out again in the weekly work of that day. So a household whose well has closed has another the next morning.

A facility with a capacity takes as many households as it could supply if each sought the average for the city. That is its capacity multiplied by the number of households that seek the good, over the total that they seek, rounded down, and at least one if it has any capacity. A facility without a limit takes everyone.

This decides who goes where, and not what they get. Each day what the facility has is divided among those who came in proportion to what they sought ([Competing claims](claims.md#dividing-a-quantity)).

### Who is turned away

The households are given places by [the rule for claims](claims.md#giving-out-places). Each has its four facilities as its choices, the nearest first. When a facility has more claims than openings, it keeps:

- those who live nearest, in whole minutes of walking one way;
- among those equally near, those who use it already;
- among the rest, those with the best lots.

The minutes are worked out from the distance in decimetres, at the ruleset's `walking_speed`, or at 5,000 m an hour if it has none, which is an assumption. The rank of a claim is twice the minutes, and one more for a household that does not use the facility already. A well serves the streets around it, and a settled district keeps its wells from one week to the next. A lot is drawn for each kind of facility whenever it is given out, on day 0 as on any other, keyed by the household's identifier and the day, with the kind's number as the counter of the draw ([Random numbers](claims.md#random-numbers)).

### Those left over

The households that none of their four could take are given a second search, outward from only the facilities that still have openings, in the same way and with the same rule.

There is no third. A household that is still left goes to its nearest facility, though that is full. The day's division there is then among more people, so everyone who uses it goes a little short. In a drought the shortage is therefore shared around each well, and the households farthest from it do not bear all of it week after week. The households sent to a full facility are counted, by district.

Only a household that can reach no facility of the kind has none, and is counted apart. It draws nothing, and buys from carriers if they sell the good.

### What is kept

For each household and kind, the simulation keeps the facility and the level distance to it in metres, rounded to the nearest. The distance is rounded only to be kept: the choice between facilities is made in decimetres. A facility is held as its place in the kind's list, in 16 bits. The list has only the facilities that anyone may use, 65,535 at most, and a run neither starts nor is loaded in a city with more of a kind. The value that is left, 65,535, stands for the nearest well on the household's own parcel, so any number of parcels may have a well. The list changes only when a facility of the kind opens or closes, and all the households are given facilities again at that dawn, so a place in it never comes to mean another facility. Nobody draws anything from a facility that has closed in the meantime. In a snapshot a facility is its [feature](snapshots.md#tables), or neither a water feature nor a building for the household's own well.

A household that is new or has moved uses the nearest to its home, full or not, until the kind is next given out. Whatever makes a household, moves one or takes its home away must have it take its facilities on the same day. For a kind without limits, nothing else does so before the next edit. A household takes its markets on the day it arrives.

### Markets

A household has one market for each group of goods ([M17](mechanisms.md#m17-market)). For each zone and group, a list holds the four markets with the least distance between centres, the first by identifier among equals. Each week, on the day its hours are allotted and before they are, a household takes the one of those with the shortest estimated trip, the first by identifier among equals. A market has no openings, since its stock is divided among its buyers.

The lists are made with the tables, and again from the tables in force at the dawn after a market opens or closes. A household whose market has closed takes another at that dawn.

### Other establishments

Private building asks how far the households of a district go to the nearest establishment of a kind, such as a bakery ([M65](mechanisms.md#m65-private-building)). For a kind that is searched for, this is the average of the distances kept for its households. For any other the estimate from the zones is enough, since it is compared with one round number and averaged over a district: for each zone, the least distance from its centre to that of a zone with an establishment of the kind, or 0 if it has one itself, averaged over the district's households. It is worked out once in 28 days.

## Congestion

Once every 91 days the simulation works out how many people pass along each segment, and from that its band of crowding.

### Flow

The flow on a segment is the walkers a day that pass along it, by the trips to work and to market and by carriage. Trips to the facilities of the exact search are left out, because they are short and stay off the main streets, and so are trips within a zone. So is the segment that a place is on.

Each trip to work or to market goes out and back, and is counted from both ends:

- from the home, along the next steps to the centre of the other place's zone, as far as the first node in that zone;
- from the other place, along the next steps to the centre of the home's zone, as far as the first node in that zone.

A segment between two nodes of the zone that the count starts from is counted twice, and any other once. So every segment of the way is counted twice, for the way out and the way back. Say that a way has two segments within the home's zone, five beyond it and one within the zone of the workplace. The count from the home gives the two segments 2 each and the five 1 each, and stops. The count from the workplace gives the last segment 2 and the five 1 each. All eight have 2. No trip is counted as going to a centre, so the streets there do not look crowded for that reason.

Trips made on some days count as their average for a day, in thousandths. The simulation gathers these trips by node and zone in one pass. A worker then adds them up for each zone in turn, starting from the nodes to which no next step leads and going on to a node when all those that lead to it are done. At each node it keeps the trips that are still in the zone they started from apart from the rest, since they count twice there. The next steps are so read twice, once to count how many lead to each node and once to add, and not once for each trip.

Carriage differs from day to day, so it is counted as it happens. On each of the 7 days before the trips are gathered, a shipment that leaves adds the units that carry it to a count for each segment of its route, for the way out and the way back, from both ends as above. The flow uses the count divided by 7, rounded down. A unit of a mode that has capital, such as a cart or a pack animal, counts as ten walkers, for the ground of about 2 m by 5 m that it takes up, against about 1 m² for each walker in a dense crowd. A porter counts as one.

The sum of the two is averaged with the flow of the quarter before, rounded down, and the average is kept as the flow. A segment's first flow is not averaged. Two parallel streets that would otherwise exchange all their traffic each quarter come to share it.

### Bands

The limits between the bands are for a minute, and the flow is for a day. The busiest hour is taken to have a fifth of the day's flow, spread evenly over its minutes and the whole width of the street. The limits are then 13,500, 18,000 and 22,050 walkers a day for each metre of width, so a street 4 m wide is slowed by more than 54,000 walkers a day. The fifth, and the ten walkers for a cart, are assumptions to be tuned, with no source.

A segment leaves its band only when the flow is clearly past the limit: it goes up when the flow is at least an eighth over the limit above it, and down when it is more than an eighth under the limit below it. It then takes the band that the flow is in. A flow that wavers about a limit therefore changes nothing.

## Rebuilds

The tables in force are a function of the street graph and of the travel state of each segment: whether it is open, its kind of leg, its factor for works and its band of crowding.

### What causes one

These take effect at the next dawn, and the tables for them are due at that dawn:

- an edit to the street graph that adds or removes a segment, changes the ends, the line, the kind or the works of one, or changes the place or the gate of a node that has segments. The order of the works does not count. Other edits, such as to a width, a rank or a node where no street ends, change no table. Edits that undo one another within a day still cause a rebuild;
- a segment that opens or closes, or whose kind of leg changes, as when a season begins or ends;
- a work on a segment that is finished, fails or is repaired;
- a change that adds, removes or moves a levy point.

The factor for works of a segment that is new, or whose work was finished, failed or repaired, is worked out afresh for that rebuild, whatever the difference, and is then both the current one and the one in force. A street that has been paved is quicker the next morning.

Crowding and gradual wear wait for the quarter. All that is due at one dawn is one rebuild.

### The calendar

Days are counted from the start of the run ([The simulation step](simulation-step.md#days)). For every whole number `m` from 0:

- on the 7 days before day `91m`, carriage is counted;
- on day `91m`, after the monthly work, the trips are gathered and the flow is given to a worker;
- at the dawn of day `91m + 7`, the flow takes effect. Each segment's current band is set from it. Its current factor for works is set from its works' condition, if that differs from the factor in force by at least an eighth of it, and is otherwise the factor in force;
- if some segment's current band or factor is then not the one in force, a rebuild from the current ones is given to a worker at that dawn, and is due at the dawn of day `91m + 28`, when they come into force. If by then none differs, nothing is rebuilt.

A quarter is 91 days and not 84 or 90, so that there are four in a year, and it is a whole number of weeks, so that the 7 days are whole market weeks. The worker has 7 simulated days for the flow and 21 for the rebuild, which at the budget of 27 ms a day is 190 ms and 570 ms, so a run at full speed waits little or not at all.

A run starts with every segment in the lowest band, and with the factors that its works give. Its first tables are made at the dawn of day 0, after the commands.

### Work on other threads

The simulation makes no threads. It gives the host a job, which holds everything the work needs and the dawn at which its result is due. The host runs the job wherever it likes. The step of the day that begins at that dawn asks the host for the result, and the host returns it, waiting if it must. A host that has none to return, or that returns the result of another job, stops the program. A host with one thread can run a job when it is given.

The searches of a rebuild can be divided among several threads, which changes how long it takes and not its result. The threads are the host's, which lends them to the job. The networks and their zones are made first, on one thread. Then each thread takes a search from a list when it has done the one before, until none is left: the searches for cart ends and landings, and one from the centre of each zone of each network. The searches for the facilities are divided in the same way after them, by kind, since the places of the facilities are on the new foot network.

What a search finds goes to a part of the tables that no other search writes, or into sums of whole numbers, which come to the same in any order. The lists of levy points are numbered in the order in which they are made, so they are made on one thread, after the searches, in the order of the zones. Each thread has memory of its own for its searches and its sums, about 3 MB at the ceiling and 11 MB at the supported maximum. Nearly all of it is the sums for the corrections.

If a search fails on one thread, by a panic, the whole rebuild fails once the other threads have stopped, and nothing that it made is used. The host has then no result to return, and stops the program.

The server divides the searches only when the clock is waiting for the rebuild, as it may after an edit to the street graph. A setting of the server gives the number of threads, which is four by default. Every other rebuild uses one thread, and so does every rebuild in a headless run.

The result is a function of the job alone, and it is used at its dawn and never before, even if it is ready early. So the speed of the computer changes how long the host waits, and never what happens in the run.

If a facility opens or closes while a rebuild is pending, the kinds searched for in the job may be out of date. Those kinds are searched for again at the dawn when the tables take effect.

### An edit while a rebuild is pending

A rebuild caused by anything but the quarter uses the bands and factors in force, and not the current ones. If a rebuild for the quarter is pending at that dawn, its job is replaced by one with the new graph and the current bands and factors, due at the same dawn as before. If a flow job is pending, its result is applied to the segments that still exist. A new segment starts in the lowest band, both in force and current, with no flow before.

If the two fall on the same dawn, the current bands and factors come into force first, and the one rebuild uses them with the new graph.

## Street edits

Streets are edited by a command ([Commands](commands.md)), as a list of [edits](edits.md). A command given while the clock runs takes effect at the next dawn, and the tables for the new streets take effect at the same dawn. The host waits for them if they are not ready.

The longest wait is the time of one rebuild and of giving out every kind of facility once. The rebuild has a budget of 500 ms at the design ceiling and 2 seconds at the supported maximum, for all the networks together. Several edits on one day are one rebuild. The host can start the work when a command is queued, by applying the queue to a copy of the city, and use the result if the queue is the same at dawn, so the wait is often shorter.

The alternative is to let the edit take effect some days later, with no wait. But then people and carts would go on using a street that is no longer there, or that is there and not in the tables, and someone who builds a bridge would see nothing change for days. A pause of half a second or a little more after an edit is the lesser cost.

At the dawn of an edit, in this order:

- the edits are applied, and places on changed segments are found again;
- zones, the cart ends, the landings, the tables, the lists of markets and the nearest facilities are replaced, all of them, since one street can change routes across the whole city;
- every kind of facility is given out again, whatever its day of the week, and each household takes its markets again;
- every worker and shipment whose two places no longer have a way between them is reported to the system that it belongs to, which ends the employment or cancels the shipment.

Every household may then have longer or shorter trips, but its hours are not allotted again until its own day of the week. To allot those of the whole city at once would put a week of that work into one day. Until then a household works the hours it had. A household whose own position the edit changes, as when its home is demolished, has its hours allotted that day ([Design](../Design.md), "Time and distance").

A shipment on its way that can still arrive keeps its day of arrival. Every rebuild but the one for the quarter has the same consequences as an edit. The one for the quarter only makes trips longer or shorter, and each household takes its markets, and the facilities of kinds with limits, by the new tables on the usual days. The distances to facilities do not depend on crowding.

While the clock is paused, edits are applied at once, and the tables for them are due before the next day runs. A command that follows an edit in the same pause is checked against the new streets, but a question about travel time is answered from the tables of the last day that ran. Before day 0 there are none, and the answer is that they are not ready.

## Snapshots

A run that is saved and loaded must go on exactly as if it had not been. A snapshot holds:

- the size of the cells of each network, or that it has a zone for each node, and whether levy points divide its zones;
- the bounds of the city when the run started, which the cells are counted from;
- whether the tables in force are those of the streets as they are, or an edit is to take effect at the next dawn;
- the travel state in force of every segment, and its current band and factor for works;
- the flow kept for each segment, and on the 7 days before day `91m` the count of carriage so far;
- if a flow is pending, its result;
- each household's facility and distance for each kind, and its market for each group;
- the lists of markets;
- which kinds of facility and which lists of markets are due at the next dawn because one opened or closed.

The tables and the nearest four facilities are not saved. They are built from the state in force by the first step after loading, which gives out every kind of facility only if it would have done so without being loaded. If no edit is waiting, a host can have them built as soon as the run is loaded, by a job that the run gives it, so that it can answer questions about travel time while the clock is paused. The result is the same. Until then, and if an edit is waiting, the answer is that they are not ready. The dawns of a pending flow and rebuild follow from the day. The job of a pending rebuild is made again from the current bands and factors, which are the ones it always uses. The street graph is the one in the snapshot, with every edit applied, because the host applies the queue of commands before it saves. An edit made in a pause, or a segment that closed on the last day, is due on the next day in both runs.

The result of a flow is saved, and not the trips it came from, which are many and by then out of date. A snapshot, or a digest, taken in the 7 days between the two therefore waits for the job. That wait is at most the length of the job, whose budget is 50 ms at the ceiling and 200 ms at the supported maximum.

All of this is part of the run state and of its [digest](run-state.md#the-digest).

## What a system may read

- The tables change only at dawn, after the commands of the day and before any other system. All day, every system and every worker reads the same tables.
- A system asks for a distance, a time, a length, the levy points or a route between two places in a network. It never reads a table directly or stores a zone's number.
- The answer may be that there is no way. Every caller must handle it.
- A system may keep a distance or a time that it has read, as a shipment keeps its day of arrival. It is then as old as the day on which it was read. What is kept for each household is renewed every week, except for its facilities of kinds without limits, which stay the nearest until an edit.
- The distance from `a` to `b` is the distance from `b` to `a`. It is an estimate, so the distance from `a` to `c` may be more than from `a` to `b` and on to `c`. No system may rely on the contrary. The length may differ, where two ways take equally long, so a system that charges by length always asks in the same direction.
- A worker that draws walkers may keep the tables of a past day for as long as it needs them. Nothing it does reaches the simulation.

## Cost and accuracy

Everything is measured on a made-up city of the design's largest size: 20,000 nodes, 30,000 segments, 60,000 households and 3,000 facilities. It is measured again on one of the supported maximum, which has four times as many of each on a plane of the same size. The cities include the awkward cases: a regular grid, where many ways are equally long; two halves joined by one bridge; winding lanes with many dead ends; a steep hill, with stairs that carts cannot use; paved main streets; gates with tolls; and canals.

### Memory

At the ceiling travel uses:

- the foot network, with 500 zones and 20,000 nodes, 13.1 MB: 10 MB of next steps, 0.5 MB each of distances and lengths, 1 MB of levies, 0.6 MB of corrections, about 0.4 MB of near distances and 0.1 MB of detours;
- a cart network, with 250 zones and at most as many nodes, 6.6 MB;
- the water network, with 250 zones and 2,000 nodes, 1.2 MB;
- tariff tables, where there are any, 1 MB for the foot network and 0.25 MB for each of the others;
- the graphs that the tables are read with, about 2.5 MB each for the foot and the cart network and 0.4 MB for the water network. A segment takes 24 bytes, and 20 more at each of its nodes, a node takes 20, and each network has an index of 4 bytes for every node and segment of the city;
- 5.4 MB for an index of the boxes of the foot network's segments, with which the places of wells and of buildings without an entrance or a frontage are found;
- 1 MB for the cart ends and for the landings on the foot and the cart network, at 16 bytes for each node;
- 4.1 MB for the facilities of 60,000 households, at 4 bytes for each kind and 8 for the household's identifier, and 7.2 MB for the nearest four of each node, at 6 bytes each for 15 kinds;
- about 1 MB for the state, flow and count of each segment and the lists of markets.

This is about 47 MB in a city that has everything, within the 48 MB that [Design](../Design.md) gives to travel tables and assignments. At the supported maximum the next-step tables and all that is kept for each household, node and segment are four times as large, and the tables with a row and a column for each zone do not grow. While a rebuild is running, the old tables and the new exist together.

### Time

These are the budgets and what has been measured, each with the process pinned to one performance core unless it says otherwise, as [Design](../Design.md) says under "Measuring":

- A rebuild of all the networks, with the nearest facilities of every kind: at most 500 ms at the ceiling and 2 seconds at the maximum, on one thread. It takes 410 to 450 ms at the ceiling: 205 to 230 ms for the tables of the foot network, 110 to 125 ms for those of the cart network, 65 to 75 ms for the nearest facilities of 15 kinds, and the rest for making the networks, the tables of the water network, and the cart ends and landings. With tolls on 20 segments it takes 450 to 500 ms. At the maximum it takes about 1.7 seconds. The searches reach up to 10 million nodes for the foot network at the ceiling, 5 million for carts, 0.5 million for water and 1.2 million for the facilities.
- The same rebuild on several threads, without pinning the process to a core. At the ceiling it takes about 270 ms on two threads, 160 to 170 ms on four, 135 to 175 ms on six and 120 ms on eight. At the maximum it takes about 930, 670, 470 and 490 ms. Making the networks and their zones, and listing the levy points, stay on one thread. Beyond four threads the gain is small at the ceiling, so four is the default of the server.
- The first build of a city, which also looks for the size of the zones: 440 to 485 ms at the ceiling and about 2.1 seconds at the maximum, without the facilities. It has no budget, since no clock waits for it.
- A flow job: at most 50 ms at the ceiling, or 5 ns for each of the 10 million next steps on foot, and 200 ms at the maximum.
- Giving out one kind of facility: within the day's 6 ms for weekly and monthly work, together with the rest of that day's work. A kind without limits costs nothing on an ordinary day. A kind with them takes 38 to 50 ms at the ceiling on its day, which is over the budget.
- Giving out every kind after an edit: with the rebuild, the longest that an edit can stop the clock. With 15 kinds the two take 0.7 to 0.8 seconds together at the ceiling.

A year has four rebuilds for the quarter, 2 seconds, which is what the design allows. Its four flow jobs take 0.2 seconds, which belong to the day's weekly and monthly work, 6 ms a day or 2.2 seconds a year. With the 9.9 seconds of the daily steps that is 11.9 seconds of the 12. A year with edits, seasons that close streets or works that fail takes up to half a second more for each day that has any.

### Accuracy

A test draws 100,000 pairs of a home and a workplace or market in the made-up city that the near rule covers, and 100,000 that it does not, and compares each estimate with an exact search on the same segments. Of each, at least 95% must be within 10% of the exact level distance or within one minute's walk at 5,000 m an hour, whichever is more. One minute is the least that matters, since hours are allotted in minutes. A tenth of a trip of 200 m is 20 m, or a quarter of a minute.

The test is made for two seeds, each on two sets of streets:

- even streets, which are level and all alike;
- uneven streets, with every fifth line paved, a third of the cross streets half as slow again, a hill 60 m high that rises by 12%, and one bridge between two halves of the city.

Lengths are compared in the same way, with the same limits on the error. At least 95% must be within them on the even streets, and 90% on the uneven ones. Less is asked of lengths because the level distance decides where people go, and the length only what a trip costs. Tables that corrected lengths as well would take more of the memory than that is worth.

At the ceiling these are within the limits, the lower of the two seeds first:

- near trips on even streets: 100% of level distances and of lengths;
- far trips on even streets: 97.8% of both;
- near trips on uneven streets: 95.9% and 96.7% of level distances, and 99.0% and 99.2% of lengths;
- far trips on uneven streets: 95.6% and 96.2% of level distances, and 94.6% of lengths.

Single trips can be much further out. The largest error found in a level distance was about 740 m, for two places 260 m apart in a straight line on either side of the river: the way over the bridge was 1,130 m, and the estimate 390 m.

Each test reports its largest error. The distances of the exact search for facilities are checked against a plain search from each home, and must be equal.

## Left out

- The number of regular trips a household makes, and how much a person carries on one, belong to the labour budget ([M32](mechanisms.md#m32-labour-budget)). The ruleset does not give them.
- Waiting at a well, at a gate or for a bridge takes no time.
- Gates that are shut at night change no distance.
- The capacity in tonnes that a work gives a segment is a limit on carriage, not on travel.
- Weather does not slow travel. A kind of leg can close for a season.
